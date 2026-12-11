//! Recognize the integer arguments which Clang only accepts after always-inlining.

use super::*;
use crate::c_ast::iterators::DFNodes;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(super) struct AsmStaticAddress {
    pub symbol: CDeclId,
    pub addend: i64,
}

impl AsmStaticAddress {
    fn offset(self, bytes: i64) -> Option<Self> {
        Some(Self {
            addend: self.addend.checked_add(bytes)?,
            ..self
        })
    }
}

#[derive(Clone, Copy, Debug)]
enum BoundAsmValue {
    Integer(i64),
    Address(AsmStaticAddress),
}

/// One static relocation environment per direct C call site.
#[derive(Debug)]
pub(super) struct SymbolicAsmPlan {
    pub sites: Vec<(CExprId, IndexMap<CExprId, AsmStaticAddress>)>,
}

impl SymbolicAsmPlan {
    pub fn call_site_index(&self, expr: CExprId) -> Option<usize> {
        self.sites
            .binary_search_by_key(&expr, |(call, _)| *call)
            .ok()
    }
}

impl<'c> Translation<'c> {
    fn is_freestanding_x86_64_linux(&self) -> bool {
        self.tcfg.emit_no_std && self.ast_context.target.starts_with("x86_64-")
            && self.ast_context.target.contains("-linux")
    }

    /// Recover a linker address without casting a Rust pointer to an integer.
    pub(super) fn asm_static_address(&self, expr: CExprId) -> Option<AsmStaticAddress> {
        self.asm_address_bound(expr, &HashMap::new())
    }

    fn asm_address_bound(
        &self,
        expr: CExprId,
        bindings: &HashMap<CDeclId, BoundAsmValue>,
    ) -> Option<AsmStaticAddress> {
        let ast = &self.ast_context;
        let expr = ast.resolve_parens(expr);
        match ast[expr].kind {
            CExprKind::Unary(_, c_ast::UnOp::AddressOf, operand, _)
            | CExprKind::ImplicitCast(_, operand, CastKind::ArrayToPointerDecay, _, _) => {
                self.asm_static_lvalue(operand, bindings)
            }
            CExprKind::ImplicitCast(
                _,
                operand,
                CastKind::BitCast | CastKind::NoOp | CastKind::LValueToRValue,
                _,
                _,
            )
            | CExprKind::ExplicitCast(_, operand, CastKind::BitCast | CastKind::NoOp, _, _) => {
                self.asm_address_bound(operand, bindings)
            }
            CExprKind::DeclRef(_, id, _) => match bindings.get(&id)? {
                BoundAsmValue::Address(address) => Some(*address),
                BoundAsmValue::Integer(_) => None,
            },
            CExprKind::Binary(
                ty,
                op @ (c_ast::BinOp::Add | c_ast::BinOp::Subtract),
                base,
                index,
                _,
                _,
            ) if self.asm_is_char_pointer(ty) => {
                let base = self.asm_address_bound(base, bindings)?;
                let offset = self.asm_integer_value(index, bindings)?;
                let offset = if matches!(op, c_ast::BinOp::Subtract) {
                    offset.checked_neg()?
                } else {
                    offset
                };
                base.offset(offset)
            }
            _ => None,
        }
    }

    fn asm_is_char_pointer(&self, ty: CQualTypeId) -> bool {
        self.ast_context
            .get_pointee_qual_type(ty.ctype)
            .is_some_and(|pointee| {
                matches!(
                    self.ast_context.resolve_type(pointee.ctype).kind,
                    CTypeKind::Char | CTypeKind::SChar | CTypeKind::UChar
                )
            })
    }

    fn asm_static_lvalue(
        &self,
        expr: CExprId,
        bindings: &HashMap<CDeclId, BoundAsmValue>,
    ) -> Option<AsmStaticAddress> {
        let ast = &self.ast_context;
        match ast[ast.resolve_parens(expr)].kind {
            CExprKind::DeclRef(_, symbol, _) => {
                let decl = &ast[symbol].kind;
                match decl {
                    CDeclKind::Variable {
                        has_static_duration: true,
                        has_thread_duration: false,
                        ..
                    } if decl.global_register_name().is_none() => {
                        Some(AsmStaticAddress { symbol, addend: 0 })
                    }
                    _ => None,
                }
            }
            CExprKind::Member(_, base, field, kind, _) => {
                let CDeclKind::Field {
                    platform_bit_offset,
                    bitfield_width: None,
                    ..
                } = ast[field].kind
                else {
                    return None;
                };
                if platform_bit_offset % 8 != 0 {
                    return None;
                }
                let base = match kind {
                    MemberKind::Dot => self.asm_static_lvalue(base, bindings)?,
                    MemberKind::Arrow => self.asm_address_bound(base, bindings)?,
                };
                base.offset(i64::try_from(platform_bit_offset / 8).ok()?)
            }
            CExprKind::ArraySubscript(ty, array, index, _)
                if matches!(
                    ast.resolve_type(ty.ctype).kind,
                    CTypeKind::Char | CTypeKind::SChar | CTypeKind::UChar
                ) =>
            {
                let base = self.asm_address_bound(array, bindings)?;
                base.offset(self.asm_integer_value(index, bindings)?)
            }
            CExprKind::Unary(_, c_ast::UnOp::Deref, operand, _) => {
                self.asm_address_bound(operand, bindings)
            }
            _ => None,
        }
    }

    fn asm_integer_value(
        &self,
        expr: CExprId,
        bindings: &HashMap<CDeclId, BoundAsmValue>,
    ) -> Option<i64> {
        let ast = &self.ast_context;
        let int = |v| match v {
            ConstIntExpr::U(v) => i64::try_from(v).ok(),
            ConstIntExpr::I(v) => Some(v),
        };
        match ast[ast.resolve_parens(expr)].kind {
            CExprKind::Literal(_, CLiteral::Integer(v, _) | CLiteral::Character(v)) => {
                i64::try_from(v).ok()
            }
            CExprKind::ConstantExpr(_, _, Some(value)) => int(value),
            CExprKind::DeclRef(_, id, _) => match ast[id].kind {
                CDeclKind::EnumConstant { value, .. } => int(value),
                _ => match bindings.get(&id)? {
                    BoundAsmValue::Integer(value) => Some(*value),
                    BoundAsmValue::Address(_) => None,
                },
            },
            CExprKind::Unary(_, c_ast::UnOp::Negate, inner, _) => {
                self.asm_integer_value(inner, bindings)?.checked_neg()
            }
            CExprKind::Binary(ty, op @ (c_ast::BinOp::Add | c_ast::BinOp::Multiply
                | c_ast::BinOp::BitAnd | c_ast::BinOp::ShiftRight), lhs, rhs, _, _)
                if self.is_freestanding_x86_64_linux() =>
            {
                use c_ast::BinOp::*;
                use CTypeKind::*;

                let left = self.asm_integer_value(lhs, bindings)?;
                let right = self.asm_integer_value(rhs, bindings)?;
                // These operands form nonnegative bit indices and byte
                // offsets. Do not model wraparound or out-of-width shifts.
                if left < 0 || right < 0 {
                    return None;
                }
                let kind = &ast.resolve_type(ty.ctype).kind;
                let width = match kind {
                    Int | UInt | Int32 | UInt32 => 32,
                    Long | ULong | LongLong | ULongLong | Int64 | UInt64 | IntPtr | UIntPtr => 64,
                    _ => return None,
                };
                let result = match op {
                    Add => left.checked_add(right)?,
                    Multiply => left.checked_mul(right)?,
                    BitAnd => left & right,
                    ShiftRight if right < width => left >> right,
                    _ => return None,
                };
                let representable = match kind {
                    Int | Int32 => i32::try_from(result).is_ok(),
                    UInt | UInt32 => u32::try_from(result).is_ok(),
                    _ => true,
                };
                representable.then_some(result)
            }
            CExprKind::ExplicitCast(ty, inner, kind, _, _)
            | CExprKind::ImplicitCast(ty, inner, kind, _, _) => {
                let value = self.asm_integer_value(inner, bindings)?;
                match kind {
                    CastKind::NoOp
                    | CastKind::LValueToRValue
                    | CastKind::BooleanToSignedIntegral => Some(value),
                    CastKind::IntegralToBoolean => Some(i64::from(value != 0)),
                    CastKind::IntegralCast => {
                        // Only accept casts that represent the same offset on AArch64.
                        let representable = match ast.resolve_type(ty.ctype).kind {
                            CTypeKind::SChar => i8::try_from(value).is_ok(),
                            CTypeKind::UChar => u8::try_from(value).is_ok(),
                            CTypeKind::Short | CTypeKind::Int16 => i16::try_from(value).is_ok(),
                            CTypeKind::UShort | CTypeKind::UInt16 => u16::try_from(value).is_ok(),
                            CTypeKind::Int | CTypeKind::Int32 => i32::try_from(value).is_ok(),
                            CTypeKind::UInt | CTypeKind::UInt32 => u32::try_from(value).is_ok(),
                            CTypeKind::Long
                            | CTypeKind::LongLong
                            | CTypeKind::Int64
                            | CTypeKind::IntPtr => true,
                            CTypeKind::ULong
                            | CTypeKind::ULongLong
                            | CTypeKind::UInt64
                            | CTypeKind::UIntPtr => value >= 0,
                            _ => false,
                        };
                        representable.then_some(value)
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    pub(super) fn asm_static_symbol_name(&self, id: CDeclId) -> TranslationResult<Ident> {
        let name = self.renamer.borrow().get(&id).ok_or_else(|| {
            TranslationError::generic("inline assembly references an unavailable static symbol")
        })?;
        if self.tcfg.reorganize_definitions {
            self.add_import(id, &name);
        }
        Ok(mk().ident(name))
    }

    pub(super) fn symbolic_asm_plan(&self, decl: CDeclId) -> Option<Rc<SymbolicAsmPlan>> {
        if let Some(cached) = self.symbolic_asm_cache.borrow().get(&decl) {
            return cached.clone();
        }
        let plan = self.find_symbolic_asm_plan(decl).map(Rc::new);
        self.symbolic_asm_cache
            .borrow_mut()
            .insert(decl, plan.clone());
        plan
    }

    fn find_symbolic_asm_plan(&self, decl: CDeclId) -> Option<SymbolicAsmPlan> {
        let ast = &self.ast_context;
        if !self.tcfg.emit_no_std
            || !(ast.target.starts_with("aarch64") || self.is_freestanding_x86_64_linux())
        {
            return None;
        }
        let CDeclKind::Function {
            is_global: false,
            is_extern: false,
            typ,
            body: Some(body),
            ref parameters,
            ref attrs,
            ..
        } = ast[decl].kind
        else {
            return None;
        };
        if !attrs.contains(&Attribute::AlwaysInline)
            || !matches!(
                ast.resolve_type(typ).kind,
                CTypeKind::Function(_, _, false, _, true)
            )
        {
            return None;
        }

        let nodes: Vec<_> = DFNodes::new(ast, body.into()).collect();
        let pointer_operands: IndexSet<_> = nodes
            .iter()
            .filter_map(|node| {
                let CStmtKind::Asm {
                    ref inputs,
                    ref labels,
                    ..
                } = ast[node.stmt()?].kind
                else {
                    return None;
                };
                (!labels.is_empty()).then_some(inputs)
            })
            .flatten()
            .filter_map(|operand| {
                if operand.constraints != "i" {
                    return None;
                }
                let expr = operand.expression;
                let ty = ast[expr].kind.get_qual_type()?;
                (ast.get_pointee_qual_type(ty.ctype).is_some()
                    && self.asm_static_address(expr).is_none())
                .then_some(expr)
            })
            .collect();

        if pointer_operands.is_empty() {
            return None;
        }
        let operand_nodes: IndexSet<_> = pointer_operands
            .iter()
            .flat_map(|&expr| DFNodes::new(ast, expr.into()))
            .collect();
        let CStmtKind::Compound(ref stmts) = ast[body].kind else {
            return None;
        };
        // A temporary defined before the rest of the function is immutable for
        // this analysis if every read or write of it is inside a selected asm
        // input expression. The address evaluator only accepts reads.
        let mut aliases = Vec::new();
        for stmt in stmts {
            let CStmtKind::Decls(ref decls) = ast[*stmt].kind else {
                break;
            };
            for id in decls {
                let CDeclKind::Variable {
                    typ,
                    initializer: Some(init),
                    has_static_duration: false,
                    ..
                } = ast[*id].kind
                else {
                    continue;
                };
                if typ.qualifiers.is_volatile {
                    continue;
                }
                let used_only_in_operands = nodes.iter().all(|node| {
                    let Some(expr) = node.expr() else { return true };
                    !matches!(ast[expr].kind, CExprKind::DeclRef(_, used, _) if used == *id)
                        || operand_nodes.contains(node)
                });
                if used_only_in_operands {
                    aliases.push((*id, init));
                }
            }
        }

        let mut sites = Vec::new();
        for &(call, ref args) in &self.asm_calls_to(decl) {
            if args.len() != parameters.len() {
                return None;
            }
            let mut bindings = HashMap::new();
            for (&param, &arg) in parameters.iter().zip(args) {
                let CDeclKind::Variable { typ, .. } = ast[param].kind else {
                    return None;
                };
                if typ.qualifiers.is_volatile
                    || (!typ.qualifiers.is_const && !(self.is_freestanding_x86_64_linux()
                        && self.asm_const_parameters(decl).iter().any(|&(_, id)| id == param)))
                {
                    continue;
                }
                // A const local can still be passed by address to C code; that
                // is outside this small constant propagation policy.
                let address_taken = nodes.iter().filter_map(|node| node.expr()).any(|expr| {
                    matches!(ast[expr].kind, CExprKind::Unary(_, c_ast::UnOp::AddressOf, inner, _)
                        if self.immediate_parameter_ref(inner) == Some(param))
                });
                if address_taken {
                    continue;
                }
                let empty = HashMap::new();
                if let Some(address) = self.asm_address_bound(arg, &empty) {
                    bindings.insert(param, BoundAsmValue::Address(address));
                } else if let Some(number) = self.asm_integer_value(arg, &empty) {
                    bindings.insert(param, BoundAsmValue::Integer(number));
                }
            }
            for (id, init) in &aliases {
                if let Some(address) = self.asm_address_bound(*init, &bindings) {
                    bindings.insert(*id, BoundAsmValue::Address(address));
                }
            }
            let addresses = pointer_operands
                .iter()
                .map(|operand| {
                    self.asm_address_bound(*operand, &bindings)
                        .map(|address| (*operand, address))
                })
                .collect::<Option<_>>()?;
            sites.push((call, addresses));
        }
        if sites.is_empty() {
            return None;
        }
        Some(SymbolicAsmPlan { sites })
    }

    fn asm_calls_to(&self, decl: CDeclId) -> Vec<(CExprId, Vec<CExprId>)> {
        let ast = &self.ast_context;
        let mut sites = Vec::new();
        for (_, enclosing) in ast.iter_decls() {
            if let CDeclKind::Function {
                body: Some(body), ..
            } = enclosing.kind
            {
                for expr in DFNodes::new(ast, body.into()).filter_map(SomeId::expr) {
                    if let CExprKind::Call(_, callee, ref args) = ast[expr].kind {
                        if self.asm_direct_callee(callee) == Some(decl) {
                            sites.push((expr, args.clone()));
                        }
                    }
                }
            }
        }
        sites.sort_by_key(|(id, _)| *id);
        sites.dedup_by_key(|(id, _)| *id);
        sites
    }

    /// Find a direct function call's C declaration.
    pub(super) fn asm_direct_callee(&self, func: CExprId) -> Option<CDeclId> {
        let CExprKind::ImplicitCast(_, declref, CastKind::FunctionToPointerDecay, _, _) =
            self.ast_context[func].kind
        else {
            return None;
        };
        let CExprKind::DeclRef(_, decl, _) = self.ast_context[declref].kind else {
            return None;
        };
        Some(decl)
    }

    /// The scalar C parameter read by an asm expression, before any harmless cast.
    fn immediate_parameter_ref(&self, mut expr: CExprId) -> Option<CDeclId> {
        loop {
            match self.ast_context[expr].kind {
                CExprKind::DeclRef(_, id, _) => return Some(id),
                CExprKind::Paren(_, inner)
                | CExprKind::ImplicitCast(
                    _,
                    inner,
                    CastKind::LValueToRValue | CastKind::NoOp | CastKind::IntegralCast,
                    _,
                    _,
                )
                | CExprKind::ExplicitCast(
                    _,
                    inner,
                    CastKind::NoOp | CastKind::IntegralCast,
                    _,
                    _,
                ) => {
                    expr = inner;
                }
                _ => return None,
            }
        }
    }

    pub(super) fn is_value_integer_parameter(&self, expr: CExprId) -> bool {
        self.immediate_parameter_ref(expr).is_some_and(|id| {
            self.function_context
                .borrow()
                .value_integer_parameters
                .contains(&id)
        })
    }

    /// Recognize legal literal shifts for constant_p without evaluating them.
    /// A signed left shift must remain representable, and overshifts are not
    /// promoted to constants. This follows the AArch64 C ABI types.
    pub(super) fn is_static_aarch64_shift(&self, expr: CExprId) -> bool {
        let ast = &self.ast_context;
        let CExprKind::Binary(ty, op @ (c_ast::BinOp::ShiftLeft | c_ast::BinOp::ShiftRight), lhs, rhs, _, _)
            = ast[ast.resolve_parens(expr)].kind
        else {
            return false;
        };
        let empty = HashMap::new();
        let Some(left) = self.asm_integer_value(lhs, &empty).filter(|v| *v >= 0) else {
            return false;
        };
        let Some(shift) = self.asm_integer_value(rhs, &empty).and_then(|v| u32::try_from(v).ok()) else {
            return false;
        };
        let (width, signed) = match ast.resolve_type(ty.ctype).kind {
            CTypeKind::Int | CTypeKind::Int32 => (32, true),
            CTypeKind::UInt | CTypeKind::UInt32 => (32, false),
            CTypeKind::Long | CTypeKind::LongLong | CTypeKind::Int64 | CTypeKind::IntPtr => (64, true),
            CTypeKind::ULong | CTypeKind::ULongLong | CTypeKind::UInt64 | CTypeKind::UIntPtr => (64, false),
            _ => return false,
        };
        if shift >= width {
            return false;
        }
        !signed || matches!(op, c_ast::BinOp::ShiftRight)
            || (i128::from(left) << shift) < (1_i128 << (width - 1))
    }

    pub(super) fn is_asm_integer_constant(&self, expr: CExprId) -> bool {
        self.is_static_integer_expression(expr)
            || self.immediate_parameter_ref(expr).is_some_and(|id| {
                self.function_context.borrow().asm_const_parameters.contains(&id)
            })
            || (self.is_freestanding_x86_64_linux()
                && self.asm_integer_value(expr, &HashMap::new()).is_some())
    }

    pub(super) fn is_x86_goto_integer_constant(&self, expr: CExprId) -> bool {
        if self.is_asm_integer_constant(expr) {
            return true;
        }
        let ast = &self.ast_context;
        if !self.is_freestanding_x86_64_linux() {
            return false;
        }
        match ast[ast.resolve_parens(expr)].kind {
            CExprKind::Binary(_, c_ast::BinOp::BitAnd | c_ast::BinOp::ShiftLeft, lhs, rhs, _, _) =>
                self.is_x86_goto_integer_constant(lhs) && self.is_x86_goto_integer_constant(rhs),
            CExprKind::ImplicitCast(_, inner, CastKind::IntegralCast | CastKind::NoOp, _, _)
            | CExprKind::ExplicitCast(_, inner, CastKind::IntegralCast | CastKind::NoOp, _, _) =>
                self.is_x86_goto_integer_constant(inner),
            _ => false,
        }
    }

    /// By-position const parameters in a private AArch64 GNU asm-goto helper.
    /// Restrict to const-qualified integer parameters that are not addressed.
    pub(super) fn asm_const_parameters(&self, decl: CDeclId) -> Vec<(usize, CDeclId)> {
        if let Some(cached) = self.asm_const_parameter_cache.borrow().get(&decl) {
            return cached.clone();
        }
        let result = self.find_asm_const_parameters(decl);
        self.asm_const_parameter_cache
            .borrow_mut()
            .insert(decl, result.clone());
        result
    }

    fn find_asm_const_parameters(&self, decl: CDeclId) -> Vec<(usize, CDeclId)> {
        let x86_linux = self.is_freestanding_x86_64_linux();
        if !self.tcfg.emit_no_std
            || !(self.ast_context.target.starts_with("aarch64") || x86_linux)
        {
            return Vec::new();
        }
        let CDeclKind::Function {
            is_global: false,
            is_extern: false,
            typ,
            body: Some(body),
            ref parameters,
            ref attrs,
            ..
        } = self.ast_context[decl].kind
        else {
            return Vec::new();
        };
        if !attrs.contains(&Attribute::AlwaysInline)
            || !matches!(
                self.ast_context.resolve_type(typ).kind,
                CTypeKind::Function(_, _, false, _, true)
            )
        {
            return Vec::new();
        }

        let mut immediates = IndexSet::new();
        let mut addressed = IndexSet::new();
        let mut input_nodes = IndexSet::new();
        let nodes: Vec<_> = DFNodes::new(&self.ast_context, body.into()).collect();
        for &node in &nodes {
            match node {
                SomeId::Stmt(stmt) => {
                    if let CStmtKind::Asm {
                        ref inputs,
                        ref labels,
                        ..
                    } = self.ast_context[stmt].kind
                    {
                        if !labels.is_empty() {
                            for input in inputs {
                                if matches!(input.constraints.as_str(), "i" | "n") {
                                    immediates
                                        .extend(self.immediate_parameter_ref(input.expression));
                                    if x86_linux {
                                        input_nodes.extend(DFNodes::new(
                                            &self.ast_context, input.expression.into(),
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
                SomeId::Expr(expr) => {
                    if let CExprKind::Unary(_, c_ast::UnOp::AddressOf, operand, _) =
                        self.ast_context[expr].kind
                    {
                        addressed.extend(self.immediate_parameter_ref(operand));
                    }
                }
                _ => {}
            }
        }

        parameters
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, param)| {
                if !immediates.contains(param) || addressed.contains(param) {
                    return false;
                }
                let CDeclKind::Variable { typ, .. } = self.ast_context[*param].kind else {
                    return false;
                };
                let kind = &self.ast_context.resolve_type(typ.ctype).kind;
                // An unqualified argument may specialize only when every use
                // is inside an immediate input expression. No local or output
                // writes can observe the lost Rust runtime binding.
                let immediate_only = x86_linux && nodes.iter().all(|node| {
                    let Some(expr) = node.expr() else { return true; };
                    !matches!(self.ast_context[expr].kind, CExprKind::DeclRef(_, id, _) if id == *param)
                        || input_nodes.contains(node)
                });
                (typ.qualifiers.is_const || immediate_only)
                    && !typ.qualifiers.is_volatile
                    && kind.is_integral_type()
                    && !kind.is_bool()
            })
            .collect()
    }
}
