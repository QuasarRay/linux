#![deny(missing_docs)]
//! This module provides basic support for converting inline assembly statements.

use std::fmt::{self as fmt, Display, Formatter};

use crate::diagnostics::TranslationResult;
use crate::c_ast::iterators::DFNodes;

use super::*;
use super::asm_immediates::AsmStaticAddress;
use log::warn;
use proc_macro2::{TokenStream, TokenTree};
use syn::__private::ToTokens;

/// An argument direction specifier for a Rust asm! expression
enum ArgDirSpec {
    In,
    Out,
    InOut,
    LateOut,
    InLateOut,
}

impl Display for ArgDirSpec {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        use ArgDirSpec::*;
        write!(
            f,
            "{}",
            match self {
                In => "in",
                Out => "out",
                InOut => "inout",
                LateOut => "lateout",
                InLateOut => "inlateout",
            }
        )
    }
}

impl ArgDirSpec {
    fn with_in(&self) -> Self {
        use ArgDirSpec::*;
        match self {
            In => In,
            Out => InOut,
            InOut => InOut,
            LateOut => InLateOut,
            InLateOut => InLateOut,
        }
    }
}

/// A machine architecture that rustc inline assembly knows about
#[derive(Copy, Clone, PartialEq)]
enum Arch {
    X86,
    X86_64,
    Arm,
    Aarch64,
    Riscv,
}

/// Parse a machine architecture from a target tuple. This is a best-effort attempt.
fn parse_arch(target_tuple: &str) -> Option<Arch> {
    if target_tuple.starts_with("x86_64") {
        Some(Arch::X86_64)
    } else if target_tuple.starts_with("i386")
        || target_tuple.starts_with("i486")
        || target_tuple.starts_with("i586")
        || target_tuple.starts_with("i686")
        || target_tuple.starts_with("x86")
    {
        Some(Arch::X86)
    } else if target_tuple.starts_with("aarch64")
        || target_tuple.starts_with("armv8")
        || target_tuple.starts_with("arm64")
    {
        Some(Arch::Aarch64)
    } else if target_tuple.starts_with("arm") || target_tuple.starts_with("thumbv") {
        Some(Arch::Arm)
    } else if target_tuple.starts_with("riscv") {
        Some(Arch::Riscv)
    } else {
        None
    }
}

fn parse_constraints(
    mut constraints: &str,
    arch: Arch,
) -> TranslationResult<(ArgDirSpec, bool, String)> {
    let parse_error = |constraints| {
        Err(TranslationError::new(
            None,
            failure::err_msg(
                "Inline assembly constraints could not be parsed: ".to_owned() + constraints,
            )
            .context(TranslationErrorKind::Generic),
        ))
    };
    use ArgDirSpec::*;
    let mut is_input = match constraints.chars().next() {
        Some('+') => {
            constraints = &constraints[1..];
            true
        }
        Some('=') => {
            constraints = &constraints[1..];
            false
        }
        _ => true,
    };

    let early_clobber = if constraints.starts_with('&') {
        constraints = &constraints[1..];
        true
    } else {
        false
    };

    let mut mem_only = if constraints.starts_with('*') {
        constraints = &constraints[1..];
        true
    } else {
        false
    };

    let mut split = constraints.splitn(2, ',');
    constraints = match split.next() {
        Some(c) => c,
        // Parse error
        _ => return parse_error(constraints),
    };
    // If a comma is present, this is an output of form =[&]foo,N
    if split.next().is_some() {
        if !is_input {
            is_input = true;
        } else {
            // '+' followed by ',' is a parse error
            return parse_error(constraints);
        }
    }

    // When x86 permits either an immediate or a general register, a
    // register is valid for both constant and runtime inputs. Match the
    // complete constraint: an immediate-only "I" or "e" is not equivalent.
    let constraints = match (arch, constraints) {
        (Arch::X86 | Arch::X86_64, "Ir" | "rI" | "er" | "re") => "r",
        (Arch::X86 | Arch::X86_64, "qi" | "iq") => "q",
        // An unsigned byte immediate or the fixed DX family (e.g. GNU Nd).
        // DX is valid for both constant and runtime inputs.
        (Arch::X86 | Arch::X86_64, "N{dx}" | "{dx}N" | "Nd" | "dN") => "{dx}",
        // AArch64's Z is the zero immediate; r remains a valid choice.
        (Arch::Aarch64, "rZ" | "Zr") => "r",
        _ => constraints,
    };

    // Handle register names
    let constraints = constraints.replace(['{', '}'], "\"");
    let mut llvm_constraints = constraints.clone();
    let mut constraints = constraints.as_str();

    // Convert (simple) constraints to ones rustc understands
    while !constraints.is_empty() {
        let (c, rest) = constraints.split_at(1);
        let c = c.chars().next().unwrap();
        match c {
            'm' => {
                mem_only = true;
                llvm_constraints = "reg".into();
            }
            'r' => {
                llvm_constraints = "reg".into();
            }
            'i' => {
                // Rust inline assembly has no constraint for that, but uses the argument as an
                // immediate value anyway
                llvm_constraints = "reg".into();
            }
            _ => {
                let is_explicit_reg = c == '"';
                let is_tied = !constraints.contains(|c: char| !c.is_ascii_digit());

                if !(is_explicit_reg || is_tied) {
                    // Attempt to parse machine-specific constraints
                    if let Some((machine_constraints, is_mem)) =
                        translate_machine_constraint(constraints, arch)
                    {
                        llvm_constraints = machine_constraints.into();
                        mem_only = is_mem;
                    } else {
                        warn!(
                            "Did not recognize inline asm constraint: {}\n\
                            It is likely that this will cause compilation errors or \
                            incorrect semantics in the translated program; please \
                            manually correct.",
                            constraints
                        );
                        llvm_constraints = constraints.into();
                    }
                }
                break;
            }
        }
        constraints = rest;
    }

    let mode = if mem_only {
        In
    } else {
        match (is_input, early_clobber) {
            (false, false) => LateOut,
            (false, true) => Out,
            (true, false) => InLateOut,
            (true, true) => InOut,
        }
    };

    Ok((mode, mem_only, llvm_constraints))
}

fn is_regname_or_int(parsed_constraint: &str) -> bool {
    parsed_constraint.contains('"') || parsed_constraint.starts_with(|c: char| c.is_ascii_digit())
}

/// Translate an architecture-specific assembly constraint from llvm/gcc
/// to those accepted by the Rust asm! macro. "Simple" (arch-independent)
/// constraints are handled in `parse_constraints`, not here.
/// See <https://gcc.gnu.org/onlinedocs/gcc/Machine-Constraints.html>,
/// <https://llvm.org/docs/LangRef.html#constraint-codes>, and
/// <https://doc.rust-lang.org/nightly/reference/inline-assembly.html#register-operands>
fn translate_machine_constraint(constraint: &str, arch: Arch) -> Option<(&str, bool)> {
    let mem = &mut false;
    // Many constraints are not handled here, because rustc does. The best we can
    let constraint = match arch {
        Arch::X86 | Arch::X86_64 => match constraint {
            // "R" => "reg_word", // rust does not support this
            "Q" => "reg_abcd",
            "q" => "reg_byte",
            "a" => "\"a\"",
            "b" => "\"b\"",
            "c" => "\"c\"",
            "d" => "\"d\"",
            "S" => "\"si\"",
            "D" => "\"di\"",
            // "A" => "a_and_d", // rust does not support this
            "U" => {
                warn!(
                    "the x86 'U' inline assembly operand constraint cannot \
                be translated correctly. It corresponds to the `clobber_abi` \
                option for `asm!`, but c2rust does not know the ABI being \
                used, so it cannot be translated automatically. Please correct \
                manually after translation."
                );
                return None;
            }
            "f" => "x87_reg",
            "t" => "\"st(0)\"",
            "u" => "\"st(1)\"",
            "x" => "xmm_reg", // this could also translate as ymm_reg
            "y" => "mmx_reg",
            "v" => "zmm_reg",
            "Yz" => "\"xmm0\"",
            "Yk" => "kreg",

            _ => return None,
        },
        Arch::Aarch64 => match constraint {
            "k" => "\"SP\"",
            "w" => "vreg",
            "x" => "vreg_low16",
            // "y" => "vreg_low8", // rust does not support this
            // "Upl" => "preg_low8", // rust does not support this
            "Upa" => "preg",
            "Q" => {
                *mem = true;
                "reg"
            }
            "Ump" => {
                *mem = true;
                "reg"
            }
            _ => return None,
        },
        Arch::Arm => match constraint {
            // "h" => "reg_8_15", // rust does not support this
            "k" => "\"SP\"",
            "l" => "reg",
            "t" => "sreg",
            "x" => "sreg_low16",
            "w" => "dreg",
            // "y" => "sreg",
            // "z" => "sreg",
            "Q" => {
                *mem = true;
                "reg"
            }
            "Uv" | "Uy" | "Uq" => {
                *mem = true;
                "reg"
            }
            _ => return None,
        },
        Arch::Riscv => match constraint {
            "f" => "freg",
            _ => return None,
        },
    };
    Some((constraint, *mem))
}

/// Register families whose width spellings we can use literally for a
/// fixed Rust operand. Keep the true constraint, not a generic GPR: these
/// families also carry implicit operands in native instructions.
fn x86_accumulator_or_data_family(constraint: &str) -> Option<[&'static str; 5]> {
    match constraint {
        "\"a\"" | "\"al\"" | "\"ax\"" | "\"eax\"" | "\"rax\"" =>
            Some(["al", "ah", "ax", "eax", "rax"]),
        "\"d\"" | "\"dl\"" | "\"dx\"" | "\"edx\"" | "\"rdx\"" =>
            Some(["dl", "dh", "dx", "edx", "rdx"]),
        _ => None,
    }
}

/// Translate a template modifier from llvm/gcc asm template argument modifiers
/// to those accepted by the Rust asm! macro. This is arch-dependent, so we need
/// to know which architecture the asm targets.
/// See <https://doc.rust-lang.org/nightly/reference/inline-assembly.html#template-modifiers>
fn translate_modifier(modifier: char, arch: Arch) -> Option<char> {
    Some(match arch {
        Arch::X86 | Arch::X86_64 => match modifier {
            'k' => 'e',
            'q' => 'r',
            'b' => 'l',
            'h' => 'h',
            'w' => 'x',
            _ => return None,
        },
        Arch::Aarch64 => modifier,
        Arch::Arm => match modifier {
            'p' | 'q' => return None,
            _ => modifier,
        },
        Arch::Riscv => modifier,
    })
}

// GCC/Clang flag outputs are implicit in the source template. Materialize
// the condition with a SETcc instruction on the same x86 flags as the C asm.
fn x86_flag_name(constraint: &str) -> Option<&str> {
    constraint
        .strip_prefix("=@cc")
        .or_else(|| constraint.strip_prefix("={@cc")?.strip_suffix('}'))
}

fn x86_setcc(condition: &str) -> Option<&'static str> {
    match condition {
        "a" | "nbe" => Some("seta"),
        "ae" | "nb" | "nc" => Some("setae"),
        "b" | "c" | "nae" => Some("setb"),
        "be" | "na" => Some("setbe"),
        "e" | "z" => Some("sete"),
        "g" | "nle" => Some("setg"),
        "ge" | "nl" => Some("setge"),
        "l" | "nge" => Some("setl"),
        "le" | "ng" => Some("setle"),
        "ne" | "nz" => Some("setne"),
        "no" => Some("setno"),
        "np" | "po" => Some("setnp"),
        "ns" => Some("setns"),
        "o" => Some("seto"),
        "p" | "pe" => Some("setp"),
        "s" => Some("sets"),
        _ => None,
    }
}

/// Rust-native asm! operands, which may be inputs, outputs, or both.
struct BidirAsmOperand {
    dir_spec: ArgDirSpec,
    mem_only: bool,
    constraints: String,
    name: Option<String>,
    condition: Option<&'static str>,
    // At least one of these is non-None
    in_expr: Option<(usize, CExprId)>,
    out_expr: Option<(usize, CExprId)>,
}

impl BidirAsmOperand {
    /// Return whether an operand is positional (as opposed to named or using an explicit register)
    fn is_positional(&self) -> bool {
        !self.constraints.contains('"') && self.name.is_none()
    }

    /// Return whether this operand occurs at the given position in the original sequence of
    /// [outputs...inputs]. For tied operands, both input and output index is considered.
    fn has_orig_idx(&self, orig_idx: usize) -> bool {
        match (self.out_expr, self.in_expr) {
            (Some((idx, _)), _) if idx == orig_idx => true,
            (_, Some((idx, _))) if idx == orig_idx => true,
            _ => false,
        }
    }
}

/// Return the register and corresponding template modifiers if the constraint
/// uses a reserved register.
fn reg_is_reserved(constraint: &str, arch: Arch) -> Option<(&str, &str)> {
    Some(match arch {
        Arch::X86 => match constraint {
            // esi is reserved on x86
            "\"esi\"" | "\"si\"" => {
                let reg = constraint.trim_matches('"');
                // "e" if esi, "" if si
                let mods = &reg[..reg.len() - 2];
                (reg, mods)
            }
            _ => return None,
        },
        Arch::X86_64 => match constraint {
            // rbx is reserved on x86_64
            "\"bl\"" | "\"bh\"" | "\"bx\"" | "\"ebx\"" | "\"rbx\"" => {
                let reg = constraint.trim_matches('"');
                let mods = if reg.len() == 2 {
                    &reg[1..] // l/h/x
                } else {
                    &reg[..1] // e/r
                };
                (reg, mods)
            }
            _ => return None,
        },
        _ => return None,
    })
}

/// Emit mov instructions and modify inline assembly operands to copy in and/or
/// out when an operand uses a reserved register. Instead of constraining the
/// operand to the reserved register, constrain it to any register and then copy
/// between the reserved register and the (suitably modified, e.g. `{0:x}`)
/// operand.
/// This also requires reordering the operands because we convert them to
/// named operands, which must precede explicit register operands.
///
/// Modifies `operands` and returns a pair of prefix and suffix strings that
/// should be appended to the assembly template.
fn rewrite_reserved_reg_operands(
    att_syntax: bool,
    arch: Arch,
    operands: &mut [BidirAsmOperand],
) -> (String, String) {
    let (mut prolog, mut epilog) = (String::new(), String::new());

    let mut rewrite_idxs = vec![];
    let mut total_positional = 0;

    // Determine which operands must be rewritten and how many
    // positional operands there are. Positional operands must precede named
    // operands, so this tells us where to reinsert operands we rewrite.
    for (i, operand) in operands.iter().enumerate() {
        if operand.is_positional() {
            total_positional += 1;
        } else if let Some((reg, mods)) = reg_is_reserved(&operand.constraints, arch) {
            rewrite_idxs.push((i, reg.to_owned(), mods.to_owned()));
        }
    }

    for (n_moved, (idx, reg, mods)) in rewrite_idxs.into_iter().enumerate() {
        let operand = &mut operands[idx];
        let name = format!("restmp{}", n_moved);
        if let Some((_idx, _in_expr)) = operand.in_expr {
            let move_input = if att_syntax {
                format!("mov %{}, {{{}:{}}}\n", reg, name, mods)
            } else {
                format!("mov {{{}:{}}}\n, {}", name, mods, reg)
            };
            prolog.push_str(&move_input);
        }
        if let Some((_idx, _out_expr)) = operand.out_expr {
            let move_output = if att_syntax {
                format!("\nmov {{{}:{}}}, %{}", name, mods, reg)
            } else {
                format!("\nmov {}, {{{}:{}}}", reg, name, mods)
            };
            epilog.push_str(&move_output);
        }
        operand.constraints = "reg".into();
        operand.name = Some(name);

        // Move operand to after all positional arguments. This does not
        // interfere with moving subsequent operands that use reserved registers
        // because explicit register operands must all come after positional
        // and named operands.
        //let (positional, named, explicit) = split_operands(operands);
        let nth_non_positional = total_positional + n_moved;
        operands.swap(idx, nth_non_positional);
    }

    (prolog, epilog)
}

/// Rename a clobber-only RBX family to an explicitly clobbered GPR. The
/// register allocator may use RBX for generic operands, so saving RBX in a
/// generic scratch operand does not provide the required disjointness.
fn rename_linux_x86_64_att_rbx_clobber(
    asm: &str,
    args: &[BidirAsmOperand],
    clobbers: &[String],
) -> Option<(String, &'static str)> {
    if args.iter().any(|arg| reg_is_reserved(&arg.constraints, Arch::X86_64).is_some()) {
        // RBX is also part of a declared input/output contract.
        return None;
    }
    let asm = remove_comments(asm);
    // Clang's LLVM operand placeholders contain braces and a width modifier,
    // but do not switch dialects or introduce labels.
    let placeholder = regex::Regex::new(r"\$\{[0-9]+(?::[A-Za-z0-9_]+)?\}").ok()?;
    if placeholder.replace_all(&asm, "operand").contains([':', '{', '}']) {
        // Labels, dialect alternatives and segment overrides are unproved.
        return None;
    }

    // Only instructions whose implicit register use cannot touch R8-R15.
    // In particular, do not rename across a call, directive, branch or macro.
    const OPS: &[&str] = &[
        "adcx", "adcxq", "add", "addq", "adox", "adoxq", "cmovc",
        "imul", "imulq", "mov", "movb", "movw", "movl", "movq",
        "mulx", "mulxq", "xor", "xorb", "xorw", "xorl", "xorq",
    ];
    if asm
        .split([';', '\n'])
        .filter_map(|line| line.split_ascii_whitespace().next())
        .any(|op| !OPS.contains(&op))
    {
        return None;
    }

    let register = regex::Regex::new(r"%([A-Za-z][A-Za-z0-9_]*)").ok()?;
    let literal_names: Vec<_> = register.captures_iter(&asm).map(|name| {
        name.get(1).expect("matched register name").as_str().to_ascii_lowercase()
    }).collect();
    if !literal_names.iter().any(|reg| matches!(reg.as_str(), "rbx" | "ebx" | "bx" | "bl"))
        || literal_names.iter().any(|reg| matches!(reg.as_str(), "ah" | "bh" | "ch" | "dh"))
    {
        // R8-R15 need a REX prefix, which cannot encode a legacy high byte.
        return None;
    }

    // A clobber alone does not supply an input value. Prove that the
    // first reference defines the full register before allowing a rename.
    // These instructions execute straight-line and a 32-bit write clears
    // the upper half in 64-bit mode.
    let first = asm.split([';', '\n']).find(|instruction| {
        register.captures_iter(instruction).any(|cap| {
            matches!(cap[1].to_ascii_lowercase().as_str(), "rbx" | "ebx" | "bx" | "bl")
        })
    })?;
    let (op, operands) = first.trim().split_once(|ch: char| ch.is_ascii_whitespace())?;
    let mut depth = 0u8;
    let operands = operands.split(|c| match c {
        '(' => { depth = depth.saturating_add(1); false }
        ')' => { depth = depth.saturating_sub(1); false }
        ',' => depth == 0,
        _ => false,
    }).map(str::trim).collect::<Vec<_>>();
    let full = |operand: &str| matches!(operand.to_ascii_lowercase().as_str(), "%rbx" | "%ebx");
    let refers = |operand: &str| register.captures_iter(operand).any(|cap| {
        matches!(cap[1].to_ascii_lowercase().as_str(), "rbx" | "ebx" | "bx" | "bl")
    });
    let defines_first = match (op, operands.as_slice()) {
        ("xor" | "xorl" | "xorq", [src, dst]) => full(dst) && src.eq_ignore_ascii_case(dst),
        ("mov" | "movl" | "movq", [src, dst]) => full(dst) && !refers(src),
        ("mulx" | "mulxq", [src, lo, hi]) => {
            !refers(src) && (full(lo) && !refers(hi) || full(hi) && !refers(lo))
        }
        _ => false,
    };
    if !defines_first {
        return None;
    }

    let explicit_names = args.iter().filter(|arg| !arg.is_positional())
        .map(|arg| arg.constraints.trim_matches('"'));
    let unavailable = literal_names.iter().map(String::as_str)
        .chain(explicit_names)
        .chain(clobbers.iter().map(|name| name.trim_start_matches('%')))
        .collect::<Vec<_>>();
    let replacement = ["r8", "r9", "r10", "r11", "r12", "r13", "r14", "r15"].into_iter()
        .find(|candidate| {
            !unavailable.iter().any(|name| {
                let name = name.to_ascii_lowercase();
                name.strip_prefix(*candidate).is_some_and(|suffix| {
                    matches!(suffix, "" | "b" | "w" | "d")
                })
            })
        })?;

    let rewritten = register.replace_all(&asm, |caps: &regex::Captures<'_>| {
        let suffix = match caps[1].to_ascii_lowercase().as_str() {
            "rbx" => "",
            "ebx" => "d",
            "bx" => "w",
            "bl" => "b",
            _ => return caps[0].to_owned(),
        };
        format!("%{replacement}{suffix}")
    }).into_owned();

    Some((rewritten, replacement))
}

/// Remove comments from an x86 assembly template. Used only to provide a less-
/// confounding input to our Intel-vs-AT&T detection in `asm_is_att_syntax`.
fn remove_comments(mut asm: &str) -> String {
    // Remove C-style comments
    let mut without_c_comments = String::with_capacity(asm.len());
    while let Some(comment_begin) = asm.find("/*") {
        let comment_len = asm[comment_begin..]
            .find("*/")
            // Comments with no terminator extend to the end of the string
            .unwrap_or_else(|| asm[comment_begin..].len());
        let before_comment = &asm[..comment_begin];
        without_c_comments.push_str(before_comment);
        asm = &asm[comment_begin + comment_len..];
    }
    // Push whatever is left after the final comment
    without_c_comments.push_str(asm);

    // Remove EOL comments from each line
    let mut without_comments = String::with_capacity(without_c_comments.len());
    for line in without_c_comments.lines() {
        if let Some(line_comment_idx) = line.find('#') {
            without_comments.push_str(&line[..line_comment_idx]);
        } else {
            without_comments.push_str(line);
        }
        without_comments.push('\n');
    }
    without_comments
}

// Deliberately only accept one direct call to a literal symbol. A numbered
// operand, directive, second instruction, or indirect call requires separate
// analysis; the fixed stack register is not a generally ignorable output.
fn is_direct_symbol_call(asm: &str) -> bool {
    let mut parts = asm.split_ascii_whitespace();
    matches!(parts.next(), Some("call" | "callq"))
        && parts.next().is_some_and(|symbol| {
            let mut chars = symbol.bytes();
            chars
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, b'_' | b'.'))
                && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.'))
        })
        && parts.next().is_none()
}

/// Recognize Linux's x86-64 hweight call/POPCNT alternative. The fallback
/// preserves registers other than the result and flags. The only operand
/// references are the original input and result of the replacement instruction.
fn x86_hweight_alternative(asm: &str) -> Option<(u32, String)> {
    if asm.bytes().filter(|&ch| ch == b'$').count() != 2
        || !asm.contains(".pushsection .altinstructions")
        || !asm.contains(".pushsection .altinstr_replacement")
    {
        return None;
    }
    let instructions: Vec<_> = asm.lines().map(str::trim).filter(|line| {
        !line.is_empty()
            && !line.starts_with(['#', '.'])
            && !line.split_once(':').is_some_and(|(label, rest)| {
                let rest = rest.trim_start();
                !label.is_empty()
                    && label.bytes().all(|ch| ch.is_ascii_digit())
                    && (rest.is_empty() || rest.starts_with(".pushsection .discard.annotate_data,"))
            })
    }).collect();
    let [fallback, replacement] = instructions.as_slice() else {
        return None;
    };
    let fallback: Vec<_> = fallback.split_ascii_whitespace().collect();
    let result = match fallback.as_slice() {
        ["call" | "callq", "__sw_hweight32"] => (32, "popcntl$2,$0", "popcntl %edi, %eax"),
        ["call" | "callq", "__sw_hweight64"] => (64, "popcntq$2,$0", "popcntq %rdi, %rax"),
        _ => return None,
    };
    let normalized: String = replacement.chars().filter(|ch| !ch.is_ascii_whitespace()).collect();
    (normalized == result.1).then(|| (result.0, asm.replacen(replacement, result.2, 1)))
}

/// Detect whether an x86(_64) extended asm template string uses AT&T syntax (vs. Intel).
/// For gcc, AT&T syntax is default... unless `-masm=intel` is passed. This
/// means we can hope but not guarantee that x86 asm with no syntax directive
/// uses AT&T syntax.
/// To handle other cases, try to heuristically detect the variant we get
/// (assuming it's actually x86 asm in the first place...).
/// As the rust x86 default is intel syntax, we need to emit the "att_syntax"
/// option if we get a hint that this asm uses AT&T syntax.
///
/// Note that this function receives the asm template after Clang's translation
/// from gcc syntax (with `%` for substitution/escapes) to LLVM syntax which
/// uses `$` for substitution/escapes. See:
/// <https://llvm.org/docs/LangRef.html#inline-assembler-expressions>
fn asm_is_att_syntax(asm: &str) -> bool {
    // First, remove comments, so we can look at only the semantically
    // significant parts of the asm template.
    let asm = &*remove_comments(asm);

    // Look for syntax directives.
    let intel_directive = asm.find(".intel_syntax");
    let att_directive = asm.find(".att_syntax");
    match (intel_directive, att_directive) {
        (Some(intel_pos), Some(att_pos)) => {
            // Both directives are present; presumably this asm switches to one at
            // its start and restores the default at the end. Whichever comes first
            // should be what the asm uses.
            att_pos < intel_pos
        }
        (Some(_intel), None) => false,
        (None, Some(_att)) => true,
        (None, None) => {
            #[allow(clippy::needless_bool)]
            if asm.contains("word ptr") {
                false
            } else if asm.contains("$$") || asm.contains('%') || asm.contains('(') {
                // Guess based on sigils used in AT&T assembly:
                // $ (escaped) for constants, % for registers, and ( for address calculations
                true
            } else if asm.contains('[') {
                // default to true, because AT&T is the default for gcc inline asm
                false
            } else {
                true
            }
        }
    }
}

/// Rewrite a LLVM inline assembly template string into an asm!-compatible one
/// by translating its references to operands (of the form $0 or $x0) to {0} or
/// {0:y} (and wrapping mem-only references in square brackets).
fn rewrite_asm(
    asm: &str,
    att_syntax: bool,
    mut input_op_mapper: impl FnMut(usize) -> Option<usize>,
    label_mapper: impl Fn(usize) -> Option<String>,
    is_mem_only: impl Fn(&str) -> bool,
    default_modifier: impl Fn(usize) -> Option<char>,
    fixed_register: impl Fn(usize, &str) -> TranslationResult<Option<&'static str>>,
    is_byte_register: impl Fn(usize) -> bool,
    is_immediate: impl Fn(usize) -> bool,
    symbol_addend: impl Fn(usize) -> Option<i64>,
    arch: Arch,
) -> TranslationResult<String> {
    let mut out = String::with_capacity(asm.len());
    let mut map_operand = |idx| {
        input_op_mapper(idx).ok_or_else(|| {
            TranslationError::generic("inline assembly template references an unavailable operand")
        })
    };

    let modifier_for = |idx, modifier| {
        if modifier == 'b' && is_byte_register(idx) {
            None // Rust reg_byte operands already spell their low byte.
        } else {
            translate_modifier(modifier, arch)
        }
    };
    // GNU %V prints the literal full-register name with no percent
    // prefix. Rust has no such template modifier. We can emit that text
    // only when the operand already has a proved physical register.
    let bare_register = |modifiers| {
        matches!(arch, Arch::X86 | Arch::X86_64) && modifiers == "V"
    };
    let unproved_bare_register = || {
        TranslationError::generic("unsupported bare x86 register modifier without a proved fixed register")
    };
    let write_immediate_prefix = |out: &mut String, idx, modifier: &str| {
        if arch == Arch::X86_64 && att_syntax && is_immediate(idx) && modifier.is_empty() {
            // GNU's default AT&T immediate operand prints a dollar sign.
            // Rust const/sym interpolations print their bare expression.
            out.push('$');
        }
    };
    let write_addend = |out: &mut String, offset: i64| {
        let operator = if offset < 0 { '-' } else { '+' };
        out.push_str(&format!("{operator} {})", offset.unsigned_abs()));
    };

    let mut first = true;
    let mut last_empty = false;

    // Iterate over $-prefixed chunks
    for chunk in asm.split('$') {
        // No modification needed for first chunk
        if first {
            first = false;
            out.push_str(chunk);
            continue;
        }

        // Pass-through $$ as one $
        if last_empty {
            last_empty = false;
            out.push('$');
            out.push_str(chunk);
            continue;
        }

        // Note empty chunks
        if chunk.is_empty() {
            last_empty = true;
            continue;
        }

        // Do not re-wrap ${...}, but do translate modifiers
        if chunk.starts_with('{') {
            // Translate operand modifiers ("template modifiers" per Rust)
            if let Some(end_idx) = chunk.find('}') {
                let ref_str = &chunk[..end_idx];
                if let Some((number, modifiers)) = ref_str[1..].split_once(':') {
                    let idx: usize = number
                        .parse()
                        .map_err(|_| TranslationError::generic("could not parse operand idx"))?;
                    if modifiers != "l" {
                        if let Some(register) = fixed_register(idx, modifiers)? {
                            let _ = map_operand(idx)?;
                            if att_syntax && !bare_register(modifiers) { out.push('%'); }
                            out.push_str(register);
                            out.push_str(&chunk[end_idx + 1..]);
                            continue;
                        }
                    }
                    if bare_register(modifiers) {
                        return Err(unproved_bare_register());
                    }
                    write_immediate_prefix(&mut out, idx, modifiers);
                    let addend = symbol_addend(idx).filter(|&offset| offset != 0);
                    if addend.is_some() {
                        out.push('(');
                    }
                    out.push('{');
                    if modifiers == "l" {
                        let label = label_mapper(idx).ok_or_else(|| {
                            TranslationError::generic(
                                "inline assembly references an unavailable label",
                            )
                        })?;
                        out.push_str(&label);
                    } else {
                        out.push_str(map_operand(idx)?.to_string().as_str());
                        let translated: String = if is_immediate(idx) {
                            if !matches!(modifiers, "" | "c")
                                && !(arch == Arch::X86_64 && att_syntax && modifiers == "a"
                                    && symbol_addend(idx).is_some())
                            {
                                return Err(TranslationError::generic(
                                    "unsupported inline assembly immediate modifier",
                                ));
                            }
                            String::new()
                        } else {
                            modifiers
                                .chars()
                                .filter_map(|modifier| modifier_for(idx, modifier))
                                .collect()
                        };
                        if !translated.is_empty() {
                            out.push(':');
                            out.push_str(&translated);
                        }
                    }
                    out.push('}');
                    if let Some(addend) = addend {
                        write_addend(&mut out, addend);
                    }
                    out.push_str(&chunk[end_idx + 1..]);
                }
            } else {
                out.push_str(chunk);
            }
            continue;
        }

        // Translate references of the form %k0 or %3, which look like $k0
        // or $3 in LLVM asm.
        if chunk.starts_with(|c: char| c.is_ascii_alphanumeric()) {
            // Find the end of the reference itself (after 'k0' or '3').
            let end_idx = chunk
                .find(|c: char| c == ',' || !c.is_ascii_alphanumeric())
                .unwrap_or(chunk.len());
            let ref_str = &chunk[..end_idx];

            let index_str;
            let mut explicit_modifiers = "";
            // If the ref string starts with a letter, it's a modifier to translate.
            if let Some(true) = ref_str.chars().next().map(|c| c.is_ascii_alphabetic()) {
                let (modifiers, index) = ref_str.split_at(1);

                index_str = index;
                explicit_modifiers = modifiers;
            } else {
                // Just digits
                index_str = ref_str;
            }
            let idx: usize = index_str
                .parse()
                .map_err(|_| TranslationError::generic("could not parse operand idx"))?;
            if let Some(register) = fixed_register(idx, explicit_modifiers)? {
                let _ = map_operand(idx)?;
                if att_syntax && !bare_register(explicit_modifiers) { out.push('%'); }
                out.push_str(register);
                out.push_str(&chunk[end_idx..]);
                continue;
            }
            if bare_register(explicit_modifiers) {
                return Err(unproved_bare_register());
            }
            let mem_only = is_mem_only(index_str);
            // Push the reference wrapped in {}, or in [{}] if mem-only
            if mem_only {
                out.push(if att_syntax { '(' } else { '[' });
            };
            write_immediate_prefix(&mut out, idx, explicit_modifiers);
            let addend = symbol_addend(idx).filter(|&offset| offset != 0);
            if addend.is_some() {
                out.push('(');
            }
            out.push('{');
            out.push_str(map_operand(idx)?.to_string().as_str());
            let mut new_modifiers: String = explicit_modifiers.chars()
                .filter_map(|modifier| modifier_for(idx, modifier))
                .collect();
            if is_immediate(idx) {
                if !matches!(explicit_modifiers, "" | "c")
                    && !(arch == Arch::X86_64 && att_syntax && explicit_modifiers == "a"
                        && symbol_addend(idx).is_some())
                {
                    return Err(TranslationError::generic(
                        "unsupported inline assembly immediate modifier",
                    ));
                }
                new_modifiers.clear();
            } else if ref_str == index_str {
                new_modifiers.extend(default_modifier(idx));
            }
            if !new_modifiers.is_empty() {
                out.push(':');
                out.push_str(&new_modifiers);
            }
            out.push('}');
            if let Some(addend) = addend {
                write_addend(&mut out, addend);
            }
            if mem_only {
                out.push(if att_syntax { ')' } else { ']' });
            };
            // Push the rest of the chunk
            out.push_str(&chunk[end_idx..]);
            continue;
        }

        // We failed to parse this operand reference
        out.push_str(chunk);
    }
    Ok(out)
}

impl<'c> Translation<'c> {
    fn tied_asm_opaque_pointer_type(&self, ty: Option<CQualTypeId>) -> Option<Box<Type>> {
        let pointee = self.ast_context.get_pointee_qual_type(ty?.ctype)?;
        if !self.ast_context.is_forward_declared_type(pointee.ctype) {
            return None;
        }
        // A C pointer to an incomplete record is thin. Its Rust extern type
        // is not Sized, so erase only the pointee for the register cast helper.
        let mutbl = if pointee.qualifiers.is_const {
            Mutability::Immutable
        } else {
            Mutability::Mutable
        };
        Some(mk().set_mutbl(mutbl).ptr_ty(mk().abs_path_ty(vec!["core", "ffi", "c_void"])))
    }

    /// Reserve a temporary used to select the destination of an assembly branch.
    pub(crate) fn fresh_asm_target(&self) -> Ident {
        mk().ident(self.renamer.borrow_mut().fresh())
    }

    /// Translate a clang assembly statement and, when needed, emit its branch selector.
    pub fn convert_asm(
        &self,
        ctx: ExprContext,
        span: Span,
        is_volatile: bool,
        asm: &str,
        inputs: &[AsmOperand],
        outputs: &[AsmOperand],
        clobbers: &[String],
        goto_target: Option<(&Ident, usize)>,
    ) -> TranslationResult<Vec<Stmt>> {
        if self.tcfg.emit_no_std
            && self.ast_context.target.starts_with("x86_64-")
            && self.ast_context.target.contains("-linux")
            && goto_target.is_none()
            && clobbers.is_empty()
            && self.tcfg.translate_asm
        {
            if let Some(stmts) = self.convert_x86_hweight_alternative(ctx, span, asm, inputs, outputs)? {
                return Ok(stmts);
            }
        }
        let specialization = self.function_context.borrow().symbolic_asm.clone();
        if let (Some((site, plan)), Some((target, _))) = (specialization, goto_target) {
            if plan.sites.first().is_some_and(|(_, addresses)| {
                inputs.iter().any(|operand| addresses.contains_key(&operand.expression))
            }) {
                // Keep the CFG target outside the match. Each monomorphization
                // emits only the code and relocs for its selected static site.
                let mut arms: Vec<syn::Arm> = Vec::new();
                for (idx, (_, addresses)) in plan.sites.iter().enumerate() {
                    let body = self.convert_asm_inner(
                        ctx, span, is_volatile, asm, inputs, outputs, clobbers,
                        goto_target, addresses, false,
                    )?;
                    let case = syn::LitInt::new(&idx.to_string(), span);
                    arms.push(syn::parse_quote!(#case => { #(#body)* }));
                }
                return Ok(vec![
                    syn::parse_quote!(let mut #target = 0usize;),
                    syn::parse_quote!(match #site { #(#arms,)* _ => ::core::unreachable!(), };),
                ]);
            }
        }
        self.convert_asm_inner(
            ctx, span, is_volatile, asm, inputs, outputs, clobbers, goto_target,
            &IndexMap::new(), true,
        )
    }

    fn convert_x86_hweight_alternative(
        &self,
        ctx: ExprContext,
        span: Span,
        asm: &str,
        inputs: &[AsmOperand],
        outputs: &[AsmOperand],
    ) -> TranslationResult<Option<Vec<Stmt>>> {
        let ([value], [count, stack]) = (inputs, outputs) else {
            return Ok(None);
        };
        if !matches!(value.constraints.as_str(), "D" | "{di}")
            || !matches!(count.constraints.as_str(), "=a" | "={ax}")
            || stack.constraints != "+r"
        {
            return Ok(None);
        }
        let stack = self.ast_context.resolve_parens(stack.expression);
        let CExprKind::DeclRef(_, register, _) = self.ast_context[stack].kind else {
            return Ok(None);
        };
        if !self.is_x86_64_linux_stack_register(&self.ast_context[register].kind) {
            return Ok(None);
        }
        let Some((width, template)) = x86_hweight_alternative(asm) else {
            return Ok(None);
        };
        let matching_width = |expr: CExprId| {
            self.ast_context[expr].kind.get_qual_type().is_some_and(|ty| {
                let kind = &self.ast_context.resolve_type(ty.ctype).kind;
                match width {
                    32 => matches!(kind, CTypeKind::Int | CTypeKind::UInt | CTypeKind::Int32 | CTypeKind::UInt32),
                    64 => matches!(kind, CTypeKind::Long | CTypeKind::ULong | CTypeKind::LongLong |
                      CTypeKind::ULongLong | CTypeKind::Int64 | CTypeKind::UInt64),
                    _ => false,
                }
            })
        };
        if !matching_width(value.expression) || !matching_width(count.expression) {
            return Ok(None);
        }

        let mut count = self.convert_expr(ctx.used(), count.expression, None)?;
        let mut value = self.convert_expr(ctx.used(), value.expression, None)?;
        let mut stmts = std::mem::take(count.stmts_mut());
        stmts.append(value.stmts_mut());
        let count = count.into_value();
        let value = value.into_value();
        let template = syn::LitStr::new(&template, span);
        // rsp is only a dummy read-write operand. Rust's default asm option
        // allows temporary stack use; keep the two real explicit registers.
        // Do not assume the runtime-patched asm is pure or preserves flags.
        stmts.push(syn::parse_quote! {
            ::core::arch::asm!(#template, in("rdi") #value, lateout("rax") #count, options(att_syntax));
        });
        Ok(Some(stmts))
    }

    // Resolve only direct metadata constants and read-only locals that have
    // no users outside the bug-record immediate inputs.
    fn bug_record_initializer(&self, expr: CExprId) -> Option<CExprId> {
        let ast = &self.ast_context;
        let direct = ast.unparenthesized_expr_id(expr);
        let source = match ast[direct].kind {
            CExprKind::ImplicitCast(_, source, CastKind::LValueToRValue, _, _) => source,
            _ => direct,
        };
        let CExprKind::DeclRef(typ, var, _) = ast[source].kind else {
            return Some(direct);
        };
        let CDeclKind::Variable { has_static_duration: false, initializer: Some(init), .. } =
            ast[var].kind else { return Some(direct); };
        if typ.qualifiers.is_volatile
            || ast[init].kind.get_type().map(|t| ast.resolve_type_id(t))
                != Some(ast.resolve_type_id(typ.ctype))
        {
            return None;
        }
        let enclosing = self.function_context.borrow().enclosing_decl?;
        let CDeclKind::Function { body: Some(body), .. } = ast[enclosing].kind else {
            return None;
        };
        let nodes: Vec<_> = DFNodes::new(ast, body.into()).collect();
        let mut allowed = IndexSet::new();
        for stmt in nodes.iter().filter_map(|node| node.stmt()) {
            if let CStmtKind::Asm { ref asm, ref inputs, .. } = ast[stmt].kind {
                if asm.contains(".pushsection __bug_table") {
                    for entry in inputs.iter().filter(|input| input.constraints == "i") {
                        let root = ast.unparenthesized_expr_id(entry.expression);
                        let child = match ast[root].kind {
                            CExprKind::ImplicitCast(_, child, CastKind::LValueToRValue, _, _) => child,
                            _ => root,
                        };
                        if matches!(ast[child].kind, CExprKind::DeclRef(_, id, _) if id == var) {
                            allowed.insert(ast.unparenthesized_expr_id(child));
                        }
                    }
                }
            }
        }
        nodes.iter().filter_map(|node| node.expr()).all(|node| {
            !matches!(ast[node].kind, CExprKind::DeclRef(_, id, _) if id == var)
                || allowed.contains(&ast.unparenthesized_expr_id(node))
        }).then_some(init)
    }

    fn is_bug_record_integer(&self, expr: CExprId) -> bool {
        if self.is_x86_goto_integer_constant(expr) {
            return true;
        }
        match self.ast_context[expr].kind {
            CExprKind::UnaryType(_, c_ast::UnTypeOp::SizeOf, None, _) => true,
            CExprKind::Binary(_, c_ast::BinOp::BitOr, lhs, rhs, _, _) =>
                self.is_bug_record_integer(lhs) && self.is_bug_record_integer(rhs),
            _ => false,
        }
    }

    fn bug_record_string(&self, expr: CExprId) -> Option<Vec<u8>> {
        let ast = &self.ast_context;
        let mut expr = ast.unparenthesized_expr_id(expr);
        loop {
            match ast[expr].kind {
                CExprKind::Literal(ty, CLiteral::String(ref bytes, 1)) =>
                    return Some(self.string_literal_bytes(ty.ctype, bytes, 1)),
                CExprKind::ImplicitCast(_, inner, CastKind::ArrayToPointerDecay | CastKind::NoOp, _, _)
                | CExprKind::ExplicitCast(_, inner, CastKind::BitCast | CastKind::NoOp, _, _) =>
                    expr = ast.unparenthesized_expr_id(inner),
                _ => return None,
            }
        }
    }

    fn convert_asm_inner(
        &self,
        ctx: ExprContext,
        span: Span,
        is_volatile: bool,
        asm: &str,
        inputs: &[AsmOperand],
        outputs: &[AsmOperand],
        clobbers: &[String],
        goto_target: Option<(&Ident, usize)>,
        specialized_symbols: &IndexMap<CExprId, AsmStaticAddress>,
        initialize_target: bool,
    ) -> TranslationResult<Vec<Stmt>> {
        if !self.tcfg.translate_asm {
            return Err(TranslationError::generic(
                "Inline assembly translation not enabled.",
            ));
        }

        let arch = match parse_arch(&self.ast_context.target) {
            Some(arch) => arch,
            None => {
                return Err(TranslationError::generic(
                    "Cannot translate inline assembly for unfamiliar architecture",
                ))
            }
        };

        let x86_att_goto = self.tcfg.emit_no_std && arch == Arch::X86_64
            && self.ast_context.target.contains("linux") && asm_is_att_syntax(asm);
        let mut immediates: HashMap<usize, Option<AsmStaticAddress>> = HashMap::new();
        let mut metadata_integers = HashMap::new();
        let mut metadata_strings = HashMap::new();
        if goto_target.is_some() {
            if !outputs.is_empty() {
                return Err(TranslationError::generic(
                    "asm goto with output operands is not supported",
                ));
            }
            for (idx, arg) in inputs.iter().enumerate() {
                if !matches!(arg.constraints.as_str(), "i" | "n") {
                    continue;
                }
                let symbol = ((arch == Arch::Aarch64 || x86_att_goto) && arg.constraints == "i")
                    .then(|| specialized_symbols.get(&arg.expression).copied()
                        .or_else(|| self.asm_static_address(arg.expression)))
                    .flatten();
                let integer = if x86_att_goto {
                    self.is_x86_goto_integer_constant(arg.expression)
                } else {
                    self.is_asm_integer_constant(arg.expression)
                };
                if (arch != Arch::Aarch64 && !x86_att_goto) || (symbol.is_none() && !integer)
                {
                    return Err(TranslationError::generic(
                        "asm goto requires a supported compile-time immediate or relocatable symbol",
                    ));
                }
                immediates.insert(idx, symbol);
            }
        } else if x86_att_goto && outputs.is_empty() && asm.contains(".pushsection __bug_table") {
            for (idx, arg) in inputs.iter().enumerate() {
                if arg.constraints != "i" || !asm.contains(&format!("${{{idx}:c}}")) {
                    continue;
                }
                if let Some(bytes) = self.bug_record_string(arg.expression) {
                    let name = mk().ident(self.renamer.borrow_mut().pick_name("c2rust_asm_string"));
                    metadata_strings.insert(idx, (name, bytes));
                    immediates.insert(idx, None);
                    continue;
                }
                if let Some(init) = self.bug_record_initializer(arg.expression)
                    .filter(|&init| self.is_bug_record_integer(init))
                {
                    metadata_integers.insert(idx, init);
                    immediates.insert(idx, None);
                    continue;
                }
                return Err(TranslationError::generic("unsupported x86 bug record immediate"));
            }
        } else if self.tcfg.emit_no_std && arch == Arch::X86_64
            && self.ast_context.target.contains("linux")
        {
            // GNU %a with an immediate address prints the symbol as a memory
            // operand. An x86 GS-relative absolute load must retain the linker
            // relocation; a bare register after %gs: is not an address.
            for (input_idx, arg) in inputs.iter().enumerate() {
                let idx = outputs.len() + input_idx;
                if arg.constraints == "i" && asm.contains(&format!("%gs:${{{idx}:a}}")) {
                    let address = self.asm_static_address(arg.expression).ok_or_else(|| {
                        TranslationError::generic(
                            "x86 GS-relative assembly requires a static symbol address",
                        )
                    })?;
                    immediates.insert(idx, Some(address));
                }
            }
        }

        // Linux's ASM_CALL_CONSTRAINT is a dummy "+r" output bound to rsp.
        // Clang uses it to account for the stack when laying out a call in
        // inline assembly. With no nostack option Rust already reserves the
        // stack and aligns it for a call. Neither compiler may assume that
        // arbitrary declared register clobbers are absent: retain them below.
        // This only handles a stack-balanced direct call with no textual
        // reference to the output, not assignment to a fixed register.
        let outputs = match outputs {
            [output]
                if arch == Arch::X86_64
                    && is_volatile
                    && inputs.is_empty()
                    && output.constraints == "+r"
                    && is_direct_symbol_call(asm) =>
            {
                let expr = self.ast_context.resolve_parens(output.expression);
                match self.ast_context[expr].kind {
                    CExprKind::DeclRef(_, id, _)
                        if self.is_x86_64_linux_stack_register(&self.ast_context[id].kind) =>
                    {
                        &[]
                    }
                    _ => outputs,
                }
            }
            _ => outputs,
        };

        self.use_feature("asm");

        fn push_expr(tokens: &mut Vec<TokenTree>, expr: Box<Expr>) {
            tokens.extend(expr.to_token_stream());
        }

        let mut stmts: Vec<Stmt> = vec![];
        let mut post_stmts: Vec<Stmt> = vec![];
        let mut tokens: Vec<TokenTree> = vec![];
        if initialize_target {
            if let Some((target, _)) = goto_target {
                stmts.push(syn::parse_quote!(let mut #target = 0usize;));
            }
        }
        let label_name = |index: usize| format!("__c2rust_asm_label{index}");
        let mut goto_labels_emitted = false;
        let mut emit_goto_labels = |tokens: &mut Vec<TokenTree>| {
            if let Some((target, count)) = goto_target {
                if !goto_labels_emitted {
                    for index in 0..count {
                        let name = mk().ident(label_name(index));
                        let case = index + 1;
                        let body: syn::Block = syn::parse_quote!({ #target = #case; });
                        tokens.push(TokenTree::Punct(Punct::new(',', Alone)));
                        tokens.push(TokenTree::Ident(name));
                        tokens.push(TokenTree::Punct(Punct::new('=', Alone)));
                        tokens.push(TokenTree::Ident(Ident::new("label", span)));
                        tokens.extend(body.to_token_stream());
                    }
                    goto_labels_emitted = true;
                }
            }
        };

        // Identify tied operands
        let mut tied_operands = HashMap::new();
        for (input_idx, AsmOperand { constraints, .. }) in inputs.iter().enumerate() {
            let constraints_digits = constraints.trim_matches(|c: char| !c.is_ascii_digit());
            if let Ok(output_idx) = constraints_digits.parse::<usize>() {
                let output_key = (output_idx, true);
                // Positional references in template count across outputs then inputs.
                // Add output count so that our index is into the full sequence and can be used for
                // positional template substitutions.
                let input_key = (input_idx + outputs.len(), false);
                tied_operands.insert(output_key, input_idx);
                tied_operands.insert(input_key, output_idx);
            }
        }

        let operand_is_mem_only = |operand: &AsmOperand| -> bool {
            if let Ok((_dir_spec, mem_only, _parsed)) =
                parse_constraints(&operand.constraints, arch)
            {
                mem_only
            } else {
                println!("could not parse asm constraints: {}", operand.constraints);
                false
            }
        };

        // Detect and pair inputs/outputs that constrain themselves to the same register
        let mut inputs_by_register = HashMap::new();
        let mut other_inputs = Vec::new();
        for (i, input) in inputs.iter().enumerate() {
            let combined_idx = i + outputs.len();
            if immediates.contains_key(&combined_idx) {
                other_inputs.push((String::new(), (combined_idx, input.clone())));
                continue;
            }
            let (_dir_spec, _mem_only, parsed) = parse_constraints(&input.constraints, arch)?;
            // Only pair operands with an explicit register or index
            if is_regname_or_int(&parsed) {
                inputs_by_register.insert(parsed, (combined_idx, input.clone()));
            } else {
                other_inputs.push((parsed, (combined_idx, input.clone())));
            }
        }

        // Convert gcc asm arguments (input and output lists) into a single list
        // of operands with explicit arg dir specs (asm!-style)

        // The unified arg list
        let mut args = Vec::new();

        // Add outputs as inout if a matching input is found, else as outputs
        for (output_idx, output) in outputs.iter().enumerate() {
            if let Some(flag) = x86_flag_name(&output.constraints)
                .filter(|_| matches!(arch, Arch::X86 | Arch::X86_64))
            {
                let condition = x86_setcc(flag).ok_or_else(|| {
                    TranslationError::generic("Unsupported x86 inline assembly flag condition")
                })?;
                let expr = self.ast_context.resolve_parens(output.expression);
                if !matches!(self.ast_context[expr].kind, CExprKind::DeclRef(..))
                    || inputs_by_register.contains_key(&output_idx.to_string())
                {
                    return Err(TranslationError::generic(
                        "Expected an untied variable for the x86 inline assembly flag output",
                    ));
                }
                args.push(BidirAsmOperand {
                    dir_spec: ArgDirSpec::LateOut,
                    mem_only: false,
                    name: None,
                    constraints: "reg_byte".into(),
                    condition: Some(condition),
                    in_expr: None,
                    out_expr: Some((output_idx, output.expression)),
                });
                continue;
            }

            match parse_constraints(&output.constraints, arch) {
                Ok((mut dir_spec, mem_only, parsed)) => {
                    // Add to args list; if a matching in_expr is found, this is
                    // an inout and we remove the output from the outputs list
                    let mut in_expr = inputs_by_register.remove(&parsed);
                    if in_expr.is_none() {
                        // Also check for by-index references to this output
                        in_expr = inputs_by_register.remove(&output_idx.to_string());
                    }
                    // Extract expression
                    let in_expr = in_expr.map(|(i, operand)| (i, operand.expression));

                    // For inouts, change the dirspec to include 'in'
                    if in_expr.is_some() {
                        dir_spec = dir_spec.with_in();
                    }
                    args.push(BidirAsmOperand {
                        dir_spec,
                        mem_only,
                        name: None,
                        constraints: parsed,
                        condition: None,
                        in_expr,
                        out_expr: Some((output_idx, output.expression)),
                    });
                }
                // Constraint could not be parsed, drop it
                Err(e) => eprintln!("{}", e),
            }
        }
        // Add unmatched inputs
        for (_, (input_idx, input)) in inputs_by_register
            .into_iter()
            .chain(other_inputs.into_iter())
        {
            let (dir_spec, mem_only, parsed) = if immediates.contains_key(&input_idx) {
                (ArgDirSpec::In, false, String::new())
            } else {
                match parse_constraints(&input.constraints, arch) {
                    Ok(x) => x,
                    Err(e) => {
                        eprintln!("{}", e);
                        continue;
                    }
                }
            };
            args.push(BidirAsmOperand {
                dir_spec,
                mem_only,
                name: None,
                constraints: parsed,
                condition: None,
                in_expr: Some((input_idx, input.expression)),
                out_expr: None,
            });
        }

        // A GNU 'q' constraint chooses a GPR with an accessible low byte.
        // On x86-64 all GPRs qualify; the operand can still carry a full
        // integer. Rust's reg_byte class, in contrast, is for an 8-bit value.
        let linux_fixed_gprs =
            arch == Arch::X86_64 && self.ast_context.target.contains("linux");
        if linux_fixed_gprs || (self.tcfg.emit_no_std && matches!(arch, Arch::X86 | Arch::X86_64)) {
            for operand in &mut args {
                // Flag outputs are materialized by setcc into a fresh u8.
                // Their source C declaration may instead be bool or a wider integer.
                if operand.mem_only || operand.condition.is_some() {
                    continue;
                }
                let types = [operand.in_expr, operand.out_expr].into_iter().flatten()
                    .filter_map(|(_, expr)| self.ast_context[expr].kind.get_qual_type())
                    .map(|typ| &self.ast_context.resolve_type(typ.ctype).kind);
                let is_byte = |kind: &CTypeKind| matches!(kind,
                    CTypeKind::Char | CTypeKind::SChar | CTypeKind::UChar | CTypeKind::Int8 | CTypeKind::UInt8);
                if self.tcfg.emit_no_std && operand.constraints == "reg"
                    && types.clone().all(is_byte) {
                    operand.constraints = "reg_byte".into();
                } else if let Some(family) = x86_accumulator_or_data_family(&operand.constraints)
                    .filter(|_| types.clone().any(is_byte) && types.clone().all(is_byte))
                {
                    // GNU names the fixed family even for a byte. Use its low
                    // byte in Rust without relinquishing the fixed register.
                    operand.constraints = format!("\"{}\"", family[0]);
                } else if self.tcfg.emit_no_std && arch == Arch::X86_64
                    && operand.constraints == "reg_byte"
                    && types.clone().all(|kind| {
                        kind.is_integral_type()
                            || matches!(kind, CTypeKind::Pointer(pointee)
                                if !matches!(self.ast_context.resolve_type(pointee.ctype).kind,
                                    CTypeKind::Function(..)))
                    })
                    && types.clone().any(|kind| !is_byte(kind))
                {
                    operand.constraints = "reg".into();
                }
            }
        }

        // Determine whether the assembly is in AT&T syntax
        let att_syntax = match arch {
            Arch::X86 | Arch::X86_64 => asm_is_att_syntax(asm),
            _ => false,
        };

        // Sort positional args before named ones.
        args.sort_by_key(|arg| !arg.is_positional());

        let renamed_clobber = (arch == Arch::X86_64
            && self.tcfg.emit_no_std
            && self.ast_context.target.contains("linux")
            && att_syntax
            && goto_target.is_none()
            && clobbers.iter().any(|reg| reg_is_reserved(&format!("\"{reg}\""), arch).is_some()))
            .then(|| rename_linux_x86_64_att_rbx_clobber(asm, &args, clobbers))
            .flatten();
        let asm = renamed_clobber.as_ref().map_or(asm, |(rewritten, _)| rewritten.as_str());

        // Add workaround for reserved registers (e.g. rbx on x86_64)
        let (prolog, epilog) = rewrite_reserved_reg_operands(att_syntax, arch, &mut args);
        if goto_target.is_some() && (!prolog.is_empty() || !epilog.is_empty()) {
            return Err(TranslationError::generic(
                "asm goto with a reserved register is not supported",
            ));
        }

        // Find new idx by searching args for one with this original idx
        let new_idx_for_orig = |orig_idx| {
            args.iter()
                .position(|operand| operand.has_orig_idx(orig_idx))
        };

        // The template references indices from Clang's original [outputs, inputs]
        // list. A merged Rust operand retains both original indices.
        let mut referenced = vec![false; args.len()];
        let rewritten_asm = rewrite_asm(
            asm,
            att_syntax,
            |idx: usize| {
                let new_idx = new_idx_for_orig(idx)?;
                referenced[new_idx] = true;
                Some(new_idx)
            },
            |idx| {
                let (_, count) = goto_target?;
                let label = idx.checked_sub(outputs.len() + inputs.len())?;
                (label < count).then(|| label_name(label))
            },
            |ref_str: &str| {
                if let Ok(idx) = ref_str.parse::<usize>() {
                    if immediates.contains_key(&idx) {
                        return false;
                    }
                    outputs
                        .iter()
                        .chain(inputs.iter())
                        .nth(idx)
                        .map(operand_is_mem_only)
                        .unwrap_or(false)
                } else {
                    false
                }
            },
            |idx| {
                if arch != Arch::X86_64 {
                    return None;
                }
                let operand = &args[new_idx_for_orig(idx)?];
                if operand.mem_only || !matches!(operand.constraints.as_str(), "reg" | "reg_abcd") {
                    return None;
                }
                // Rust's default x86-64 GPR spelling uses the full register.
                // Clang's unmodified reference already uses the C operand's
                // width. Use the original expression, not a widened register
                // type chosen for a tied input/output pair.
                let expr = outputs.iter().chain(inputs).nth(idx)?.expression;
                let typ = self.ast_context[expr].kind.get_qual_type()?;
                match self.ast_context.resolve_type(typ.ctype).kind {
                    CTypeKind::Short | CTypeKind::UShort | CTypeKind::Int16 | CTypeKind::UInt16
                        if self.tcfg.emit_no_std =>
                    {
                        Some('x')
                    }
                    CTypeKind::Int | CTypeKind::UInt | CTypeKind::Int32 | CTypeKind::UInt32 => {
                        Some('e')
                    }
                    _ => None,
                }
            },
            |idx, modifier| {
                if arch != Arch::X86_64 || !(linux_fixed_gprs || self.tcfg.emit_no_std) {
                    return Ok(None);
                }
                let Some(operand) = new_idx_for_orig(idx).map(|pos| &args[pos]) else {
                    return Ok(None);
                };
                let Some(family) = x86_accumulator_or_data_family(&operand.constraints) else {
                    return Ok(None);
                };
                if operand.mem_only {
                    return Err(TranslationError::generic(
                        "unsupported memory reference through an x86 fixed-register operand",
                    ));
                }
                let slot = match modifier {
                    "b" => Some(0),
                    "h" => Some(1),
                    "w" => Some(2),
                    "k" => Some(3),
                    "q" | "V" => Some(4),
                    "" => outputs.iter().chain(inputs).nth(idx)
                        .and_then(|op| self.ast_context[op.expression].kind.get_qual_type())
                        .and_then(|ty| match self.ast_context.resolve_type(ty.ctype).kind {
                            CTypeKind::Char | CTypeKind::SChar | CTypeKind::UChar
                                | CTypeKind::Int8 | CTypeKind::UInt8 => Some(0),
                            CTypeKind::Short | CTypeKind::UShort
                                | CTypeKind::Int16 | CTypeKind::UInt16 => Some(2),
                            CTypeKind::Int | CTypeKind::UInt
                                | CTypeKind::Int32 | CTypeKind::UInt32 => Some(3),
                            CTypeKind::Long | CTypeKind::ULong | CTypeKind::LongLong
                                | CTypeKind::ULongLong | CTypeKind::Int64 | CTypeKind::UInt64
                                | CTypeKind::IntPtr | CTypeKind::UIntPtr
                                | CTypeKind::Pointer(_) => Some(4),
                            _ => None,
                        }),
                    _ => None,
                };
                slot.map(|i| Some(family[i])).ok_or_else(|| TranslationError::generic(
                    "unsupported width for an x86 fixed-register template operand",
                ))
            },
            |idx| {
                new_idx_for_orig(idx).is_some_and(|new_idx| args[new_idx].constraints == "reg_byte")
            },
            |idx| immediates.contains_key(&idx),
            |idx| immediates.get(&idx).and_then(|value| value.map(|addr| addr.addend)),
            arch,
        )?;

        let empty_template = asm.trim().is_empty();
        let mut rewritten_asm = prolog + &rewritten_asm;
        for (idx, operand) in args.iter().enumerate() {
            let empty_register_barrier = empty_template
                && (operand.in_expr.is_some() && operand.out_expr.is_none()
                    || operand.out_expr.is_some()
                        && matches!(operand.dir_spec, ArgDirSpec::InOut | ArgDirSpec::InLateOut));
            if let Some(condition) = operand.condition {
                rewritten_asm.push_str(&format!("\n{condition} {{{idx}}}"));
            } else if matches!(arch, Arch::X86 | Arch::X86_64)
                && (operand.mem_only || empty_register_barrier)
                && operand.is_positional()
                && !referenced[idx]
            {
                // GNU asm allows operand dependencies outside the template.
                // Keep the input evaluation and any read-write optimization
                // barrier without adding an instruction. Rust counts the
                // operand use in the comment.
                rewritten_asm.push_str(&format!("\n/* {{{idx}}} */"));
            }
        }
        rewritten_asm.push_str(&epilog);

        // Emit assembly template
        for line in rewritten_asm.split('\n') {
            push_expr(&mut tokens, mk().lit_expr(line.to_string() + "\n"));
            tokens.push(TokenTree::Punct(Punct::new(',', Alone)));
        }
        tokens.pop();

        // Memory outputs are lowered to pointer inputs in Rust. They still
        // write memory, and they do not count as outputs for asm!'s pure option.
        let has_memory_output = args
            .iter()
            .any(|arg| arg.mem_only && arg.out_expr.is_some());
        let has_register_output = args
            .iter()
            .any(|arg| !arg.mem_only && arg.out_expr.is_some());

        // Outputs and Inputs
        let mut operand_renames = HashMap::new();
        for operand in args {
            // Rust label operands are named, so they must precede explicit registers.
            if !operand.is_positional() && operand.name.is_none() {
                emit_goto_labels(&mut tokens);
            }
            tokens.push(TokenTree::Punct(Punct::new(',', Alone)));

            if let Some((idx, expr)) = operand.in_expr {
                if let Some(immediate) = immediates.get(&idx) {
                    if let Some((name, bytes)) = metadata_strings.get(&idx) {
                        let literal = syn::LitByteStr::new(bytes, span);
                        let len = bytes.len();
                        stmts.push(syn::parse_quote!(static #name: [u8; #len] = *#literal;));
                        tokens.push(TokenTree::Ident(Ident::new("sym", span)));
                        tokens.push(TokenTree::Ident(name.clone()));
                        continue;
                    }
                    if let Some(address) = immediate {
                        let symbol = self.asm_static_symbol_name(address.symbol)?;
                        tokens.push(TokenTree::Ident(Ident::new("sym", span)));
                        tokens.push(TokenTree::Ident(symbol));
                        continue;
                    }
                    let expr = metadata_integers.get(&idx).copied().unwrap_or(expr);
                    let mut expr = self.convert_expr(ctx.used(), expr, None)?;
                    if !expr.stmts_mut().is_empty() {
                        return Err(TranslationError::generic(
                            "inline assembly immediate requires a constant Rust expression",
                        ));
                    }
                    tokens.push(TokenTree::Ident(Ident::new("const", span)));
                    push_expr(&mut tokens, expr.into_value());
                    continue;
                }
            }

            // First, convert output expr if present
            let out_expr = if let Some((output_idx, out_expr)) = operand.out_expr {
                let qual_type = self.ast_context[out_expr].kind.get_qual_type();
                let mut out_expr = self.convert_expr(ctx.used(), out_expr, None)?;
                stmts.append(out_expr.stmts_mut());
                let mut out_expr = out_expr.into_value();

                if operand.condition.is_some() {
                    let qual_type = qual_type.ok_or_else(|| {
                        TranslationError::generic("Missing type of x86 inline assembly flag output")
                    })?;
                    let typ = &self.ast_context.resolve_type(qual_type.ctype).kind;
                    let flag_name = mk().ident_expr(&self.renamer.borrow_mut().fresh());
                    stmts.push(syn::parse_quote!(let #flag_name: u8;));
                    if typ.is_bool() {
                        post_stmts.push(syn::parse_quote!(#out_expr = #flag_name != 0;));
                    } else if typ.is_integral_type() {
                        let target = self.convert_type(qual_type.ctype)?;
                        post_stmts.push(syn::parse_quote!(#out_expr = #flag_name as #target;));
                    } else {
                        return Err(TranslationError::generic(
                            "Expected an integer or boolean x86 inline assembly flag output",
                        ));
                    }
                    out_expr = flag_name;
                }

                if operand.mem_only {
                    // If the constraint string contains `*`, then
                    // c2rust-ast-exporter added it (there's no gcc equivalent);
                    // in this case, we need to do what clang does and pass in
                    // the operand by-address instead of by-value. Kernel
                    // asm can address unaligned fields or add a segment base
                    // itself; a typed Rust reference would promise validity
                    // and alignment *before* that assembly has run.
                    out_expr = if self.tcfg.emit_no_std {
                        self.use_feature("raw_ref_op");
                        mk().mutbl().raw_borrow_expr(out_expr)
                    } else {
                        mk().mutbl().borrow_expr(out_expr)
                    };
                }

                if let Some(_tied_operand) = tied_operands.get(&(output_idx, true)) {
                    // If we have an input operand tied to an output operand,
                    // we need to replicate clang's behavior: the inline assembly
                    // uses the larger type internally, and the smaller value gets
                    // extended to the larger one before the call, and truncated
                    // back after (if needed). For portability, we moved the
                    // type conversions into the `c2rust-asm-casts` crate,
                    // so we call into that one from here.

                    // Save the place once without holding a Rust mutable
                    // reference across the evaluations of the C inputs.
                    // A C input may read this same place before asm writes it.
                    self.use_feature("raw_ref_op");
                    let output_name = self.renamer.borrow_mut().fresh();
                    let mut output_place = mk().mutbl().raw_borrow_expr(out_expr);
                    if let Some(erased) = self.tied_asm_opaque_pointer_type(qual_type) {
                        // Both pointer value types have the same thin layout.
                        // The cast does not access the incomplete C object.
                        output_place = mk().cast_expr(output_place, mk().mutbl().ptr_ty(erased));
                    }
                    let output_local =
                        mk().local(mk().ident_pat(&output_name), None, Some(output_place));
                    stmts.push(mk().local_stmt(Box::new(output_local)));

                    // `let mut freshN;`
                    let inner_name = self.renamer.borrow_mut().fresh();
                    let inner_local = mk().local(mk().ident_pat(&inner_name), None, None);
                    stmts.push(mk().local_stmt(Box::new(inner_local)));

                    out_expr = mk().ident_expr(&inner_name);
                    operand_renames.insert(output_idx, (output_name, inner_name));
                }
                Some(out_expr)
            } else {
                None
            };

            // Then, handle input expr if present
            let in_expr = if let Some((input_idx, in_expr)) = operand.in_expr {
                let qual_type = self.ast_context[in_expr].kind.get_qual_type();
                let mut in_expr = self.convert_expr(ctx.used(), in_expr, None)?;
                stmts.append(in_expr.stmts_mut());
                let mut in_expr = in_expr.into_value();

                if operand.mem_only {
                    in_expr = if self.tcfg.emit_no_std {
                        self.use_feature("raw_ref_op");
                        mk().raw_borrow_expr(in_expr)
                    } else {
                        mk().borrow_expr(in_expr)
                    };
                }
                if let Some(tied_operand) = tied_operands.get(&(input_idx, false)) {
                    self.use_crate(ExternCrate::C2RustAsmCasts);

                    // Import the trait into scope
                    self.with_cur_file_item_store(|item_store| {
                        item_store.add_use(true, vec!["c2rust_asm_casts".into()], "RawAsmCastTrait");
                    });

                    let (output_name, inner_name) = operand_renames.get(tied_operand).unwrap();

                    if let Some(erased) = self.tied_asm_opaque_pointer_type(qual_type) {
                        in_expr = mk().cast_expr(in_expr, erased);
                    }
                    let input_name = self.renamer.borrow_mut().fresh();
                    let input_local = mk().local(mk().ident_pat(&input_name), None, Some(in_expr));
                    stmts.push(mk().local_stmt(Box::new(input_local)));

                    // Replace `in_expr` with
                    // The raw output is only a type witness before the assembly.
                    let path_expr = mk().path_expr(vec!["c2rust_asm_casts", "AsmCast", "cast_in_raw"]);
                    let output = mk().ident_expr(output_name);
                    let input = mk().ident_expr(input_name);
                    in_expr = mk().call_expr(path_expr, vec![output.clone(), input.clone()]);

                    // Append the cast-out call after the assembly macro:
                    // Write back without constructing a Rust reference to a
                    // possibly unaligned output, such as a packed C field.
                    let path_expr = mk().path_expr(vec!["c2rust_asm_casts", "AsmCast", "cast_out_raw"]);
                    let inner = mk().ident_expr(inner_name);
                    let cast_out = mk().call_expr(path_expr, vec![output, input, inner]);
                    post_stmts.push(mk().semi_stmt(cast_out));
                }
                Some(in_expr)
            } else {
                None
            };

            // Emit "name =" if a name is given
            if let Some(name) = operand.name {
                push_expr(&mut tokens, mk().ident_expr(name));
                tokens.push(TokenTree::Punct(Punct::new('=', Alone)));
            }

            // Emit dir_spec(constraint), quoting constraint if needed
            push_expr(&mut tokens, mk().ident_expr(operand.dir_spec.to_string()));
            let constraints_ident = if is_regname_or_int(&operand.constraints) {
                mk().lit_expr(operand.constraints.trim_matches('"'))
            } else {
                mk().ident_expr(operand.constraints)
            };

            // Emit input and/or output expressions, separated by "=>" if both
            push_expr(&mut tokens, mk().paren_expr(constraints_ident));
            if let Some(in_expr) = in_expr {
                let in_expr_span = in_expr.span();
                push_expr(&mut tokens, in_expr);
                if out_expr.is_some() {
                    tokens.push(TokenTree::Punct(Punct::new('=', Joint)));
                    tokens.push(TokenTree::Punct(Punct::new('>', Alone)));
                } else {
                    // If inout but no out expr was given, mark clobbered ('_')
                    if let ArgDirSpec::InOut | ArgDirSpec::InLateOut = operand.dir_spec {
                        tokens.push(TokenTree::Punct(Punct::new('=', Joint)));
                        tokens.push(TokenTree::Punct(Punct::new('>', Alone)));

                        tokens.push(TokenTree::Ident(Ident::new("_", in_expr_span)));
                    }
                }
            }
            if let Some(out_expr) = out_expr {
                push_expr(&mut tokens, out_expr);
            }
        }

        emit_goto_labels(&mut tokens);

        // Clang adds an implicit flags clobber to x86 inline assembly
        // even when the C clobber list does not spell out "cc".
        let mut preserves_flags = !matches!(arch, Arch::X86 | Arch::X86_64);
        let mut read_only = !has_memory_output;

        // Clobbers
        let mut explicit_scratch = renamed_clobber.as_ref().map(|(_, reg)| *reg);
        for clobber in clobbers {
            // Process and drop non-register clobbers
            if clobber == "cc" {
                preserves_flags = false;
                continue;
            };
            if clobber == "memory" {
                read_only = false;
                continue;
            };

            // Rust rejects an explicit operand for this register, but a
            // generic register class can still allocate it. Dropping the
            // clobber or using a generic scratch operand can silently
            // violate the original assembly's register contract.
            let quoted = format!("\"{}\"", clobber);
            let clobber = if reg_is_reserved(&quoted, arch).is_some() {
                if renamed_clobber.is_none() {
                    return Err(TranslationError::generic(
                        "cannot translate inline assembly with a reserved x86 register clobber",
                    ));
                }
                // Aliases of the same original physical register share one clobber.
                let Some(reg) = explicit_scratch.take() else { continue };
                reg
            } else {
                clobber.as_str()
            };

            tokens.push(TokenTree::Punct(Punct::new(',', Alone)));
            let result = mk().call_expr(mk().ident_expr("out"), vec![mk().lit_expr(clobber)]);
            push_expr(&mut tokens, result);
            push_expr(&mut tokens, mk().ident_expr("_"));
        }

        // Options
        {
            let mut options = vec![];
            if preserves_flags {
                options.push(mk().ident_expr("preserves_flags"));
            }
            if !is_volatile && goto_target.is_none() {
                // Pure cannot be applied if we have no outputs
                if read_only && has_register_output {
                    options.push(mk().ident_expr("pure"));
                    options.push(mk().ident_expr("readonly"));
                }
                // We never emit [pure, nomem] right now, but it would be nice
            }

            if att_syntax {
                options.push(mk().ident_expr("att_syntax"));
            }

            if !options.is_empty() {
                tokens.push(TokenTree::Punct(Punct::new(',', Alone)));
                let result = mk().call_expr(mk().ident_expr("options"), options);
                push_expr(&mut tokens, result);
            }
        }

        self.with_cur_file_item_store(|item_store| {
            item_store.add_use(true, vec!["core".into(), "arch".into()], "asm");
        });

        let mac = mk().mac(
            mk().path(vec!["asm"]),
            tokens.into_iter().collect::<TokenStream>(),
            MacroDelimiter::Paren(Default::default()),
        );
        let mac = mk().mac_expr(mac);
        let mac = mk().span(span).semi_stmt(mac);
        stmts.push(mac);

        // Push the post-macro statements
        stmts.extend(post_stmts);

        Ok(stmts)
    }
}
