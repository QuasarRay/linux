#![deny(missing_docs)]
//! Implementations of clang's builtin functions

use crate::format_translation_err;

use super::*;

/// The C alloca builtin returns void*, but Vec<u8>::as_mut_ptr returns u8*.
/// Preserve the C pointer type in the translated Rust expression.
fn cast_alloca_to_void_ptr(expr: Box<Expr>) -> Box<Expr> {
    mk().cast_expr(
        expr,
        mk().mutbl().ptr_ty(mk().abs_path_ty(vec!["core", "ffi", "c_void"])),
    )
}

/// The argument type for a libc builtin function
#[derive(Copy, Clone, PartialEq)]
enum LibcFnArgType {
    /// char* or void*
    Mem,
    /// size_t
    Size,
    /// int or char
    Int,
}

impl<'c> Translation<'c> {
    /// Convert a call to a rotate builtin.
    fn convert_builtin_rotate(
        &self,
        ctx: ExprContext,
        args: &[CExprId],
        rotate_method_name: &'static str,
    ) -> TranslationResult<WithStmts<Box<Expr>>> {
        // Emit `arg0.{method_name}(arg1)`
        let arg0 = self.convert_expr(ctx.used(), args[0], None)?;
        let arg1 = self.convert_expr(ctx.used(), args[1], None)?;
        arg0.and_then(|arg0| {
            arg1.and_then(|arg1| {
                let arg1 = mk().cast_expr(arg1, mk().path_ty(vec!["u32"]));
                let method_call_expr = mk().method_call_expr(arg0, rotate_method_name, vec![arg1]);
                self.convert_side_effects_expr(
                    ctx,
                    WithStmts::new_val(method_call_expr),
                    "Builtin is not supposed to be used",
                )
            })
        })
    }

    /// Convert a call to a builtin function to a Rust expression
    pub fn convert_builtin(
        &self,
        ctx: ExprContext,
        call: CExprId,
        fexp: CExprId,
        args: &[CExprId],
        result_ty: CQualTypeId,
    ) -> TranslationResult<WithStmts<Box<Expr>>> {
        let expr = &self.ast_context[fexp];
        let src_loc = &expr.loc;
        let decl_id = match expr.kind {
            CExprKind::DeclRef(_, decl_id, _) => decl_id,
            _ => {
                return Err(TranslationError::generic(
                    "Expected declref when processing builtin",
                ))
            }
        };

        let builtin_name: &str = match self.ast_context[decl_id].kind {
            CDeclKind::Function { ref name, .. } => name,
            _ => {
                return Err(TranslationError::generic(
                    "Expected function when processing builtin",
                ))
            }
        };

        match builtin_name {
            "__builtin_huge_valf" => Ok(WithStmts::new_val(
                mk().abs_path_expr(vec!["core", "f32", "INFINITY"]),
            )),
            "__builtin_huge_val" | "__builtin_huge_vall" => Ok(WithStmts::new_val(
                mk().abs_path_expr(vec!["core", "f64", "INFINITY"]),
            )),
            "__builtin_inff" => Ok(WithStmts::new_val(
                mk().abs_path_expr(vec!["core", "f32", "INFINITY"]),
            )),
            "__builtin_inf" | "__builtin_infl" => Ok(WithStmts::new_val(
                mk().abs_path_expr(vec!["core", "f64", "INFINITY"]),
            )),
            "__builtin_nanf" => Ok(WithStmts::new_val(
                mk().abs_path_expr(vec!["core", "f32", "NAN"]),
            )),
            "__builtin_nan" => Ok(WithStmts::new_val(
                mk().abs_path_expr(vec!["core", "f64", "NAN"]),
            )),
            "__builtin_nanl" => {
                self.use_crate(ExternCrate::F128);

                Ok(WithStmts::new_val(
                    mk().abs_path_expr(vec!["f128", "f128", "NAN"]),
                ))
            }
            "__builtin_signbit" | "__builtin_signbitf" | "__builtin_signbitl" => {
                // Long doubles require the Float trait from num_traits to call this method
                if builtin_name == "__builtin_signbitl" {
                    self.with_cur_file_item_store(|item_store| {
                        item_store.add_use(true, vec!["num_traits".into()], "Float");
                    });
                }

                let val = self.convert_expr(ctx.used(), args[0], None)?;

                Ok(val.map(|v| {
                    let val = mk().method_call_expr(v, "is_sign_negative", vec![]);

                    mk().cast_expr(val, mk().abs_path_ty(vec!["core", "ffi", "c_int"]))
                }))
            }
            "__builtin_ffs" | "__builtin_ffsl" | "__builtin_ffsll" => {
                let val = self.convert_expr(ctx.used(), args[0], None)?;

                Ok(val.map(|x| {
                    let add = BinOp::Add(Default::default());
                    let zero = mk().lit_expr(mk().int_lit(0, ""));
                    let one = mk().lit_expr(mk().int_lit(1, ""));
                    let cmp = BinOp::Eq(Default::default());
                    let zeros = mk().method_call_expr(x.clone(), "trailing_zeros", vec![]);
                    let zeros_cast = mk().cast_expr(zeros, mk().path_ty(vec!["i32"]));
                    let zeros_plus1 = mk().binary_expr(add, zeros_cast, one);
                    let block = mk().block(vec![mk().expr_stmt(zero.clone())]);
                    let cond = mk().binary_expr(cmp, x, zero);

                    mk().ifte_expr(cond, block, Some(zeros_plus1))
                }))
            }
            "__builtin_clz" | "__builtin_clzl" | "__builtin_clzll" => {
                let val = self.convert_expr(ctx.used(), args[0], None)?;
                Ok(val.map(|x| {
                    let zeros = mk().method_call_expr(x, "leading_zeros", vec![]);
                    mk().cast_expr(zeros, mk().path_ty(vec!["i32"]))
                }))
            }
            "__builtin_ctz" | "__builtin_ctzl" | "__builtin_ctzll" => {
                let val = self.convert_expr(ctx.used(), args[0], None)?;
                Ok(val.map(|x| {
                    let zeros = mk().method_call_expr(x, "trailing_zeros", vec![]);
                    mk().cast_expr(zeros, mk().path_ty(vec!["i32"]))
                }))
            }
            "__builtin_bswap16" | "__builtin_bswap32" | "__builtin_bswap64" => {
                let val = self.convert_expr(ctx.used(), args[0], None)?;
                Ok(val.map(|x| mk().method_call_expr(x, "swap_bytes", vec![])))
            }
            "__builtin_fabs" | "__builtin_fabsf" | "__builtin_fabsl" => {
                let val = self.convert_expr(ctx.used(), args[0], None)?;
                Ok(val.map(|x| mk().method_call_expr(x, "abs", vec![])))
            }
            "__builtin_isfinite" | "__builtin_isnan" => {
                let val = self.convert_expr(ctx.used(), args[0], None)?;

                let seg = match builtin_name {
                    "__builtin_isfinite" => "is_finite",
                    "__builtin_isnan" => "is_nan",
                    _ => panic!(),
                };
                Ok(val.map(|x| {
                    let call = mk().method_call_expr(x, seg, vec![]);
                    mk().cast_expr(call, mk().path_ty(vec!["i32"]))
                }))
            }
            "__builtin_isinf_sign" => {
                // isinf_sign(x) -> fabs(x) == infinity ? (signbit(x) ? -1 : 1) : 0
                let val = self.convert_expr(ctx.used(), args[0], None)?;
                Ok(val.map(|x| {
                    let inner_cond = mk().method_call_expr(x.clone(), "is_sign_positive", vec![]);
                    let one = mk().lit_expr(mk().int_lit(1, ""));
                    let minus_one = mk().unary_expr(
                        UnOp::Neg(Default::default()),
                        mk().lit_expr(mk().int_lit(1, "")),
                    );
                    let one_block = mk().block(vec![mk().expr_stmt(one)]);
                    let inner_ifte = mk().ifte_expr(inner_cond, one_block, Some(minus_one));
                    let zero = mk().lit_expr(mk().int_lit(0, ""));
                    let outer_cond = mk().method_call_expr(x, "is_infinite", vec![]);
                    let inner_ifte_block = mk().block(vec![mk().expr_stmt(inner_ifte)]);
                    mk().ifte_expr(outer_cond, inner_ifte_block, Some(zero))
                }))
            }
            "__builtin_flt_rounds" => {
                // LLVM simply lowers this to the constant one which means
                // that floats are rounded to the nearest number.
                // https://github.com/llvm-mirror/llvm/blob/master/lib/CodeGen/IntrinsicLowering.cpp#L470
                Ok(WithStmts::new_val(mk().lit_expr(mk().int_lit(1, "i32"))))
            }
            "__builtin_expect" => self.convert_expr(ctx.used(), args[0], None),

            "__builtin_return_address"
                if self.tcfg.emit_no_std
                    && self.ast_context.target.starts_with("x86_64-")
                    && self.ast_context.target.contains("-linux-") =>
            {
                let [depth] = args else {
                    return Err(TranslationError::generic("invalid return_address operand"));
                };
                let depth = self.ast_context.unwrap_cast_expr(*depth);
                if !matches!(self.ast_context[depth].kind, CExprKind::Literal(_, CLiteral::Integer(0, _))) {
                    return Err(TranslationError::generic(
                        "__builtin_return_address supports only literal depth zero on freestanding x86-64 Linux",
                    ));
                }
                // Match Clang's LLVM operation rather than assuming anything
                // about the translated function's physical stack prologue.
                self.use_feature("link_llvm_intrinsics");
                let intrinsic = mk().ident(self.renamer.borrow_mut().fresh());
                Ok(WithStmts::new_unsafe_val(syn::parse_quote!({
                    unsafe extern "C" {
                        #[link_name = "llvm.returnaddress"]
                        fn #intrinsic(depth: u32) -> *mut ::core::ffi::c_void;
                    }
                    #intrinsic(0)
                })))
            }

            "__builtin_extract_return_addr"
                if self.ast_context.target.starts_with("x86_64-")
                    && self.ast_context.target.contains("-linux-") =>
            {
                // Clang's x86-64 Linux code generation uses the input pointer
                // as-is. Other ABIs may need target-specific adjustment.
                let [address] = args else {
                    return Err(TranslationError::generic("invalid extract_return_addr operand"));
                };
                self.convert_expr(ctx.used(), *address, None)
            }

            "__builtin_popcount" | "__builtin_popcountl" | "__builtin_popcountll" => {
                let val = self.convert_expr(ctx.used(), args[0], None)?;
                Ok(val.map(|x| {
                    let zeros = mk().method_call_expr(x, "count_ones", vec![]);
                    mk().cast_expr(zeros, mk().path_ty(vec!["i32"]))
                }))
            }
            "__builtin_bzero" => {
                let ptr_stmts = self.convert_expr(ctx.used(), args[0], None)?;
                let n_stmts = self.convert_expr(ctx.used(), args[1], None)?;
                let write_bytes = mk().abs_path_expr(vec!["core", "ptr", "write_bytes"]);
                let zero = mk().lit_expr(mk().int_lit(0, "u8"));
                ptr_stmts.and_then(|ptr| {
                    Ok(n_stmts.map(|n| mk().call_expr(write_bytes, vec![ptr, zero, n])))
                })
            }

            // If the target does not support data prefetch, the address expression is evaluated if
            // it includes side effects but no other code is generated and GCC does not issue a warning.
            // void __builtin_prefetch (const void *addr, ...);
            "__builtin_prefetch" => self.convert_expr(ctx.unused(), args[0], None),

            "__builtin_memset" if self.tcfg.emit_no_std => {
                self.convert_exprs(ctx.used(), args, None)?.and_then(|args| {
                    let [dest, fill, count] = args.as_slice() else {
                        return Err(TranslationError::generic("expected three byte-fill arguments"));
                    };
                    let dst = mk().ident(self.renamer.borrow_mut().fresh());
                    let byte = mk().ident(self.renamer.borrow_mut().fresh());
                    let len = mk().ident(self.renamer.borrow_mut().fresh());
                    let value = syn::parse_quote! {{
                        let #dst: *mut ::core::ffi::c_void = #dest;
                        let #byte = #fill as u8;
                        let #len = #count as usize;
                        if #len != 0 {
                            ::core::ptr::write_bytes(#dst.cast::<u8>(), #byte, #len);
                        }
                        #dst
                    }};
                    self.convert_side_effects_expr(
                        ctx,
                        WithStmts::new_unsafe_val(value),
                        "byte fill result is unused",
                    )
                })
            }
            "__builtin_memcpy" | "__builtin_memmove" if self.tcfg.emit_no_std => {
                let ptr_fn = if builtin_name == "__builtin_memcpy" {
                    mk().abs_path_expr(vec!["core", "ptr", "copy_nonoverlapping"])
                } else {
                    mk().abs_path_expr(vec!["core", "ptr", "copy"])
                };
                self.convert_exprs(ctx.used(), args, None)?.and_then(|args| {
                    let [dest, src, count] = args.as_slice() else {
                        return Err(TranslationError::generic("expected three byte copy arguments"));
                    };
                    let dst = mk().ident(self.renamer.borrow_mut().fresh());
                    let value = syn::parse_quote! {{
                        let #dst: *mut ::core::ffi::c_void = #dest;
                        #ptr_fn(#src as *const u8, #dst.cast::<u8>(), #count as usize);
                        #dst
                    }};
                    self.convert_side_effects_expr(
                        ctx,
                        WithStmts::new_unsafe_val(value),
                        "byte copy result is unused",
                    )
                })
            }
            "__builtin_memcmp"
                if self.tcfg.emit_no_std
                    && self.ast_context.target.starts_with("x86_64-")
                    && self.ast_context.target.contains("-linux-") =>
            {
                self.convert_exprs(ctx.used(), args, None)?.and_then(|args| {
                    let [left, right, count] = args.as_slice() else {
                        return Err(TranslationError::generic("expected three byte comparison arguments"));
                    };
                    let compare = mk().ident(self.renamer.borrow_mut().fresh());
                    // Clang's non-inlined implementation calls the target's
                    // memcmp symbol. The freestanding consumer, not a Rust
                    // libc dependency, supplies that symbol.
                    let value = syn::parse_quote! {{
                        unsafe extern "C" {
                            #[link_name = "memcmp"]
                            fn #compare(
                                left: *const ::core::ffi::c_void,
                                right: *const ::core::ffi::c_void,
                                count: usize,
                            ) -> ::core::ffi::c_int;
                        }
                        #compare(
                            #left as *const ::core::ffi::c_void,
                            #right as *const ::core::ffi::c_void,
                            #count as usize,
                        )
                    }};
                    self.convert_side_effects_expr(
                        ctx,
                        WithStmts::new_unsafe_val(value),
                        "byte comparison result is unused",
                    )
                })
            }
            "__builtin_memcpy" | "__builtin_memcmp" | "__builtin_memmove" | "__builtin_strncmp"
            | "__builtin_strncpy" | "__builtin_strncat" => self.convert_libc_fns(
                builtin_name,
                ctx,
                args,
                &[LibcFnArgType::Mem, LibcFnArgType::Mem, LibcFnArgType::Size],
            ),
            "__builtin_memchr" | "__builtin_memset" => self.convert_libc_fns(
                builtin_name,
                ctx,
                args,
                &[LibcFnArgType::Mem, LibcFnArgType::Int, LibcFnArgType::Size],
            ),
            "__builtin_strchr" | "__builtin_strrchr" => self.convert_libc_fns(
                builtin_name,
                ctx,
                args,
                &[LibcFnArgType::Mem, LibcFnArgType::Int],
            ),
            "__builtin_strndup" | "__builtin_strnlen" => self.convert_libc_fns(
                builtin_name,
                ctx,
                args,
                &[LibcFnArgType::Mem, LibcFnArgType::Size],
            ),
            "__builtin_strdup" | "__builtin_strlen" => {
                self.convert_libc_fns(builtin_name, ctx, args, &[LibcFnArgType::Mem])
            }
            "__builtin_strcmp" | "__builtin_strcat" | "__builtin_strcpy" | "__builtin_strcspn"
            | "__builtin_strpbrk" | "__builtin_strspn" | "__builtin_strstr" => self
                .convert_libc_fns(
                    builtin_name,
                    ctx,
                    args,
                    &[LibcFnArgType::Mem, LibcFnArgType::Mem],
                ),

            "__builtin_add_overflow"
            | "__builtin_sadd_overflow"
            | "__builtin_saddl_overflow"
            | "__builtin_saddll_overflow"
            | "__builtin_uadd_overflow"
            | "__builtin_uaddl_overflow"
            | "__builtin_uaddll_overflow" => {
                self.convert_overflow_arith(ctx, "overflowing_add", args)
            }

            "__builtin_sub_overflow"
            | "__builtin_ssub_overflow"
            | "__builtin_ssubl_overflow"
            | "__builtin_ssubll_overflow"
            | "__builtin_usub_overflow"
            | "__builtin_usubl_overflow"
            | "__builtin_usubll_overflow" => {
                self.convert_overflow_arith(ctx, "overflowing_sub", args)
            }

            "__builtin_mul_overflow"
            | "__builtin_smul_overflow"
            | "__builtin_smull_overflow"
            | "__builtin_smulll_overflow"
            | "__builtin_umul_overflow"
            | "__builtin_umull_overflow"
            | "__builtin_umulll_overflow" => {
                self.convert_overflow_arith(ctx, "overflowing_mul", args)
            }

            "__builtin_constant_p" => {
                let target = self.ast_context.target.as_str();
                let aarch64 = target.starts_with("aarch64");
                let x86_linux = target.starts_with("x86_64") && target.contains("linux");
                if self.tcfg.emit_no_std && (aarch64 || x86_linux) {
                    let [arg] = args else {
                        return Err(TranslationError::generic("invalid constant_p operand"));
                    };
                    if self.is_asm_integer_constant(*arg)
                        || (aarch64 && self.is_static_aarch64_shift(*arg))
                    {
                        return Ok(WithStmts::new_val(mk().lit_expr(mk().int_lit(1, ""))));
                    }
                    // Let LLVM recognize facts exposed by inlining, as Clang
                    // does. The C operand is unevaluated, so use this only for
                    // a plain by-value integer or enum parameter (possibly cast).
                    if self.is_value_integer_parameter(*arg) {
                        self.use_feature("core_intrinsics");
                        let intrinsic =
                            mk().abs_path_expr(vec!["core", "intrinsics", "is_val_statically_known"]);
                        let ty = mk().abs_path_ty(vec!["core", "ffi", "c_int"]);
                        return Ok(self.convert_expr(ctx.used(), *arg, None)?.map(|value| {
                            mk().cast_expr(mk().call_expr(intrinsic, vec![value]), ty)
                        }));
                    }
                }
                // Refuse to evaluate an arbitrary (potentially effectful) operand.
                Ok(WithStmts::new_val(mk().lit_expr(mk().int_lit(0, ""))))
            }

            "__builtin_dynamic_object_size" => {
                let [pointer, mode] = args else {
                    return Err(TranslationError::generic("invalid dynamic object-size arguments"));
                };
                let CExprKind::Literal(_, CLiteral::Integer(mode, _)) = self.ast_context[*mode].kind
                else {
                    return Err(TranslationError::generic("unproven dynamic object-size mode"));
                };
                if self.supports_fixed_dynamic_bounds() {
                    if let Some([(0, recorded_mode, recipe)]) =
                        self.ast_context.call_object_size_args.get(&call).map(Vec::as_slice)
                    {
                        if u64::from(*recorded_mode) == mode {
                            let bound = match *recipe {
                                CObjectBound::ArrayRemaining { bytes, stride, index } =>
                                    Some(self.lower_array_remaining(ctx, bytes, stride, index)?),
                                CObjectBound::ConditionalExact { condition, true_bytes, false_bytes } =>
                                    Some(self.lower_conditional_exact(ctx, condition,
                                                                      true_bytes, false_bytes)?),
                                _ => None,
                            };
                            if let Some(bound) = bound {
                                let ty = self.convert_type(result_ty.ctype)?;
                                return Ok(WithStmts::new_val(mk().cast_expr(bound, ty)));
                            }
                        }
                    }
                }
                // Clang's CGBuiltin.cpp uses a hidden bound in these
                // directions only. This is the builtin lookup rule, not
                // a license to rewrite a different callee's hidden ABI.
                let bound = self.incoming_object_bound_with_mode(*pointer)
                    .filter(|(incoming, _)| {
                        u64::from(*incoming) == mode
                            || matches!((*incoming, mode), (0, 1) | (3, 2))
                    })
                    .map(|(_, ident)| ident);
                let Some(bound) = bound else {
                    return Err(format_translation_err!(
                        self.ast_context.display_loc(src_loc),
                        "Unimplemented builtin __builtin_dynamic_object_size: unproven runtime bound (mode {}: {})",
                        mode,
                        self.describe_missing_object_bound(*pointer, mode)
                    ));
                };
                let ty = self.convert_type(result_ty.ctype)?;
                Ok(WithStmts::new_val(mk().cast_expr(mk().ident_expr(bound), ty)))
            }

            "__builtin_object_size" => {
                // Preserve the unknown-size fallback when C's object-size analysis
                // cannot be reproduced. In freestanding mode take the actual size_t
                // representation from Clang and do not evaluate the pointer argument.
                let (ptr_arg, size_t) = if self.tcfg.emit_no_std {
                    let CDeclKind::Function { typ, .. } = self.ast_context[decl_id].kind else {
                        unreachable!("builtin name was resolved to a function");
                    };
                    let CTypeKind::Function(ret, ..) = self.ast_context.resolve_type(typ).kind else {
                        return Err(TranslationError::generic("expected object size function type"));
                    };
                    (
                        WithStmts::new_val(()),
                        self.convert_type(self.ast_context.resolve_type_id(ret.ctype))?,
                    )
                } else {
                    self.use_crate(ExternCrate::Libc);
                    (
                        self.convert_expr(ctx.unused(), args[0], None)?.map(|_| ()),
                        mk().abs_path_ty(vec!["libc", "size_t"]),
                    )
                };
                let type_arg = self.convert_expr(ctx.used(), args[1], None)?;
                ptr_arg.and_then(|_| {
                    Ok(type_arg.map(|type_arg| {
                        let type_and_2 = mk().binary_expr(
                            BinOp::BitAnd(Default::default()),
                            type_arg,
                            mk().lit_expr(mk().int_lit(2, "")),
                        );
                        let if_cond = mk().binary_expr(
                            BinOp::Eq(Default::default()),
                            type_and_2,
                            mk().lit_expr(mk().int_lit(0, "")),
                        );
                        let minus_one = mk().unary_expr(
                            UnOp::Neg(Default::default()),
                            mk().lit_expr(mk().int_lit(1, "isize")),
                        );
                        let if_expr = mk().ifte_expr(
                            if_cond,
                            mk().block(vec![mk().expr_stmt(minus_one)]),
                            Some(mk().lit_expr(mk().int_lit(0, "isize"))),
                        );
                        mk().cast_expr(if_expr, size_t)
                    }))
                })
            }

            "__builtin_va_start" => {
                if ctx.is_unused() && args.len() == 2 {
                    if let Some(va_id) = self.match_vastart(args[0]) {
                        if self.ast_context.get_decl(&va_id).is_some() {
                            let dst = if self.modern_x86_va_list() {
                                self.convert_modern_va_list_place(ctx.used(), args[0])?
                            } else {
                                self.convert_expr(ctx.used(), args[0], None)?
                            };
                            let fn_ctx = self.function_context.borrow();
                            let src = fn_ctx.get_va_list_arg_name();

                            let call_expr =
                                mk().method_call_expr(mk().ident_expr(src), "clone", vec![]);
                            let assign_expr = mk().assign_expr(dst.to_expr(), call_expr);
                            let stmt = mk().semi_stmt(assign_expr);

                            return Ok(WithStmts::new(
                                vec![stmt],
                                self.panic_or_err("va_start stub"),
                            ));
                        }
                    }
                }
                Err(TranslationError::generic("Unsupported va_start"))
            }
            "__builtin_va_copy" => {
                if ctx.is_unused() && args.len() == 2 {
                    if self.match_vacopy_destination(args[0], args[1]).is_some() {
                        let (dst, src) = if self.modern_x86_va_list() {
                            let dst = self.convert_modern_va_list_place(ctx.used(), args[0])?;
                            let src = self.convert_expr(ctx.used(), args[1], None)?.map(
                                |value| mk().unary_expr(UnOp::Deref(Default::default()), value),
                            );
                            (dst, src)
                        } else {
                            (
                                self.convert_expr(ctx.used(), args[0], None)?,
                                self.convert_expr(ctx.used(), args[1], None)?,
                            )
                        };

                        let call_expr = mk().method_call_expr(src.to_expr(), "clone", vec![]);
                        let assign_expr = mk().assign_expr(dst.to_expr(), call_expr);
                        let stmt = mk().semi_stmt(assign_expr);

                        return Ok(WithStmts::new(
                            vec![stmt],
                            self.panic_or_err("va_copy stub"),
                        ));
                    }
                }
                Err(TranslationError::generic("Unsupported va_copy"))
            }
            "__builtin_va_end" => {
                if ctx.is_unused() && args.len() == 1 {
                    if let Some(_va_id) = self.match_vaend(args[0]) {
                        // nothing to do since `VaListImpl`s get `Drop`'ed.
                        return Ok(WithStmts::new_val(self.panic("va_end stub")));
                    }
                }
                Err(TranslationError::generic("Unsupported va_end"))
            }

            "__builtin_alloca" => {
                let count = self.convert_expr(ctx.used(), args[0], None)?;
                count.and_then(|count| {
                    // Get `alloca` allocation storage.
                    let mut fn_ctx = self.function_context.borrow_mut();
                    let alloca_allocations_name =
                        &*fn_ctx.alloca_allocations_name.get_or_insert_with(|| {
                            self.renamer.borrow_mut().pick_name("alloca_allocations")
                        });

                    // alloca_allocations.push(std::vec::from_elem(0, count));
                    let init_expr = vec_expr(
                        mk().lit_expr(mk().int_unsuffixed_lit(0)),
                        cast_int(count, "usize", false),
                    );
                    let push_stmt = mk().semi_stmt(mk().method_call_expr(
                        mk().ident_expr(alloca_allocations_name),
                        "push",
                        vec![init_expr],
                    ));

                    // alloca_allocations.last_mut().unwrap().as_mut_ptr()
                    let last_mut_expr = mk().method_call_expr(
                        mk().ident_expr(alloca_allocations_name),
                        "last_mut",
                        vec![],
                    );
                    let unwrap_expr = mk().method_call_expr(last_mut_expr, "unwrap", vec![]);
                    let as_mut_ptr_expr = mk().method_call_expr(unwrap_expr, "as_mut_ptr", vec![]);

                    Ok(WithStmts::new(vec![push_stmt], cast_alloca_to_void_ptr(as_mut_ptr_expr)))
                })
            }

            "__builtin_ia32_pause" => {
                let fn_name = "_mm_pause";
                self.import_simd_function(fn_name)?;
                let ident = mk().ident_expr(fn_name);
                let call = mk().call_expr(ident, vec![]);
                self.convert_side_effects_expr(
                    ctx,
                    WithStmts::new_val(call),
                    "Builtin is not supposed to be used",
                )
            }

            "__builtin_arm_yield" => {
                let fn_name = "__yield";
                self.use_feature("stdsimd");
                // TODO See #1298.
                // In Rust 1.7, `#![feature(stdsimd)]` was removed and split into (at least):
                // `#![feature("stdarch_arm_hints")]` and
                // `#![cfg_attr(target_arch = "arm", feature(stdarch_arm_neon_intrinsics))]`.
                // self.use_feature("stdarch_arm_hints");
                // self.use_feature("stdarch_arm_neon_intrinsics"); // TODO need to add `cfg_attr` support.
                self.import_arch_function("arm", fn_name);
                self.import_arch_function("aarch64", fn_name);
                let ident = mk().ident_expr(fn_name);
                let call = mk().call_expr(ident, vec![]);
                self.convert_side_effects_expr(
                    ctx,
                    WithStmts::new_val(call),
                    "Builtin is not supposed to be used",
                )
            }

            // SIMD builtins:
            "__builtin_ia32_aeskeygenassist128" => {
                self.convert_simd_builtin(ctx, "_mm_aeskeygenassist_si128", args)
            }
            "__builtin_ia32_aesimc128" => self.convert_simd_builtin(ctx, "_mm_aesimc_si128", args),
            "__builtin_ia32_aesenc128" => self.convert_simd_builtin(ctx, "_mm_aesenc_si128", args),
            "__builtin_ia32_aesenclast128" => {
                self.convert_simd_builtin(ctx, "_mm_aesenclast_si128", args)
            }
            "__builtin_ia32_aesdec128" => self.convert_simd_builtin(ctx, "_mm_aesdec_si128", args),
            "__builtin_ia32_aesdeclast128" => {
                self.convert_simd_builtin(ctx, "_mm_aesdeclast_si128", args)
            }
            "__builtin_ia32_pshufw" => self.convert_simd_builtin(ctx, "_mm_shuffle_pi16", args),
            "__builtin_ia32_shufps" => self.convert_simd_builtin(ctx, "_mm_shuffle_ps", args),
            "__builtin_ia32_shufpd" => self.convert_simd_builtin(ctx, "_mm_shuffle_pd", args),
            "__builtin_ia32_shufps256" => self.convert_simd_builtin(ctx, "_mm256_shuffle_ps", args),
            "__builtin_ia32_shufpd256" => self.convert_simd_builtin(ctx, "_mm256_shuffle_pd", args),
            "__builtin_ia32_pshufd" => self.convert_simd_builtin(ctx, "_mm_shuffle_epi32", args),
            "__builtin_ia32_pshufhw" => self.convert_simd_builtin(ctx, "_mm_shufflehi_epi16", args),
            "__builtin_ia32_pshuflw" => self.convert_simd_builtin(ctx, "_mm_shufflelo_epi16", args),
            "__builtin_ia32_pslldqi128_byteshift" => {
                self.convert_simd_builtin(ctx, "_mm_slli_si128", args)
            }
            "__builtin_ia32_pshufd256" => {
                self.convert_simd_builtin(ctx, "_mm256_shuffle_epi32", args)
            }
            "__builtin_ia32_pshufhw256" => {
                self.convert_simd_builtin(ctx, "_mm256_shufflehi_epi16", args)
            }
            "__builtin_ia32_pshuflw256" => {
                self.convert_simd_builtin(ctx, "_mm256_shufflelo_epi16", args)
            }
            "__builtin_ia32_palignr128" => self.convert_simd_builtin(ctx, "_mm_alignr_epi8", args),
            "__builtin_ia32_palignr256" => {
                self.convert_simd_builtin(ctx, "_mm256_alignr_epi8", args)
            }
            "__builtin_ia32_permti256" => {
                self.convert_simd_builtin(ctx, "_mm256_permute2x128_si256", args)
            }
            "__builtin_ia32_vec_ext_v4si" => {
                self.convert_simd_builtin(ctx, "_mm_extract_epi32", args)
            }
            "__builtin_ia32_vec_ext_v16qi" => {
                self.convert_simd_builtin(ctx, "_mm_extract_epi8", args)
            }
            "__builtin_ia32_vec_ext_v2di" => {
                self.convert_simd_builtin(ctx, "_mm_extract_epi64", args)
            }
            "__builtin_ia32_vperm2f128_pd256" => {
                self.convert_simd_builtin(ctx, "_mm256_permute2f128_pd", args)
            }
            "__builtin_ia32_roundps" => self.convert_simd_builtin(ctx, "_mm_round_ps", args),
            "__builtin_ia32_roundss" => self.convert_simd_builtin(ctx, "_mm_round_ss", args),
            "__builtin_ia32_roundpd" => self.convert_simd_builtin(ctx, "_mm_round_pd", args),
            "__builtin_ia32_roundsd" => self.convert_simd_builtin(ctx, "_mm_round_sd", args),
            "__builtin_ia32_blendpd" => self.convert_simd_builtin(ctx, "_mm_blend_pd", args),
            "__builtin_ia32_blendps" => self.convert_simd_builtin(ctx, "_mm_blend_ps", args),
            "__builtin_ia32_pblendw128" => self.convert_simd_builtin(ctx, "_mm_blend_epi16", args),
            "__builtin_ia32_dpps" => self.convert_simd_builtin(ctx, "_mm_dp_ps", args),
            "__builtin_ia32_dppd" => self.convert_simd_builtin(ctx, "_mm_dp_pd", args),
            "__builtin_ia32_insertps128" => self.convert_simd_builtin(ctx, "_mm_insert_ps", args),
            "__builtin_ia32_vec_ext_v4sf" => self.convert_simd_builtin(ctx, "_mm_extract_ps", args),
            "__builtin_ia32_vec_set_v16qi" => {
                self.convert_simd_builtin(ctx, "_mm_insert_epi8", args)
            }
            "__builtin_ia32_vec_set_v2di" => {
                self.convert_simd_builtin(ctx, "_mm_insert_epi64", args)
            }
            "__builtin_ia32_vec_ext_v8si" => {
                self.convert_simd_builtin(ctx, "_mm256_extract_epi32", args)
            }
            "__builtin_ia32_mpsadbw128" => self.convert_simd_builtin(ctx, "_mm_mpsadbw_epu8", args),
            "__builtin_ia32_pcmpistrm128" => self.convert_simd_builtin(ctx, "_mm_cmpistrm", args),
            "__builtin_ia32_pcmpistri128" => self.convert_simd_builtin(ctx, "_mm_cmpistri", args),
            "__builtin_ia32_pcmpestrm128" => self.convert_simd_builtin(ctx, "_mm_cmpestrm", args),
            "__builtin_ia32_pcmpistria128" => self.convert_simd_builtin(ctx, "_mm_cmpistra", args),
            "__builtin_ia32_pcmpistric128" => self.convert_simd_builtin(ctx, "_mm_cmpistrc", args),
            "__builtin_ia32_pcmpistrio128" => self.convert_simd_builtin(ctx, "_mm_cmpistro", args),
            "__builtin_ia32_pcmpistris128" => self.convert_simd_builtin(ctx, "_mm_cmpistrs", args),
            "__builtin_ia32_pcmpistriz128" => self.convert_simd_builtin(ctx, "_mm_cmpistrz", args),
            "__builtin_ia32_pcmpestria128" => self.convert_simd_builtin(ctx, "_mm_cmpestra", args),
            "__builtin_ia32_pcmpestric128" => self.convert_simd_builtin(ctx, "_mm_cmpestrc", args),
            "__builtin_ia32_pcmpestrio128" => self.convert_simd_builtin(ctx, "_mm_cmpestro", args),
            "__builtin_ia32_pcmpestris128" => self.convert_simd_builtin(ctx, "_mm_cmpestrs", args),
            "__builtin_ia32_pcmpestriz128" => self.convert_simd_builtin(ctx, "_mm_cmpestrz", args),

            "__sync_val_compare_and_swap_1"
            | "__sync_val_compare_and_swap_2"
            | "__sync_val_compare_and_swap_4"
            | "__sync_val_compare_and_swap_8"
            | "__sync_val_compare_and_swap_16"
            | "__sync_bool_compare_and_swap_1"
            | "__sync_bool_compare_and_swap_2"
            | "__sync_bool_compare_and_swap_4"
            | "__sync_bool_compare_and_swap_8"
            | "__sync_bool_compare_and_swap_16" => {
                let arg0 = self.convert_expr(ctx.used(), args[0], None)?;
                let arg1 = self.convert_expr(ctx.used(), args[1], None)?;
                let arg2 = self.convert_expr(ctx.used(), args[2], None)?;
                arg0.and_then(|arg0| {
                    arg1.and_then(|arg1| {
                        arg2.and_then(|arg2| {
                            let returns_val = builtin_name.starts_with("__sync_val");
                            self.convert_atomic_cxchg(
                                ctx,
                                "atomic_cxchg_seqcst_seqcst",
                                arg0,
                                arg1,
                                arg2,
                                returns_val,
                            )
                        })
                    })
                })
            }
            "__sync_fetch_and_add_1"
            | "__sync_fetch_and_add_2"
            | "__sync_fetch_and_add_4"
            | "__sync_fetch_and_add_8"
            | "__sync_fetch_and_add_16"
            | "__sync_fetch_and_sub_1"
            | "__sync_fetch_and_sub_2"
            | "__sync_fetch_and_sub_4"
            | "__sync_fetch_and_sub_8"
            | "__sync_fetch_and_sub_16"
            | "__sync_fetch_and_or_1"
            | "__sync_fetch_and_or_2"
            | "__sync_fetch_and_or_4"
            | "__sync_fetch_and_or_8"
            | "__sync_fetch_and_or_16"
            | "__sync_fetch_and_and_1"
            | "__sync_fetch_and_and_2"
            | "__sync_fetch_and_and_4"
            | "__sync_fetch_and_and_8"
            | "__sync_fetch_and_and_16"
            | "__sync_fetch_and_xor_1"
            | "__sync_fetch_and_xor_2"
            | "__sync_fetch_and_xor_4"
            | "__sync_fetch_and_xor_8"
            | "__sync_fetch_and_xor_16"
            | "__sync_fetch_and_nand_1"
            | "__sync_fetch_and_nand_2"
            | "__sync_fetch_and_nand_4"
            | "__sync_fetch_and_nand_8"
            | "__sync_fetch_and_nand_16"
            | "__sync_add_and_fetch_1"
            | "__sync_add_and_fetch_2"
            | "__sync_add_and_fetch_4"
            | "__sync_add_and_fetch_8"
            | "__sync_add_and_fetch_16"
            | "__sync_sub_and_fetch_1"
            | "__sync_sub_and_fetch_2"
            | "__sync_sub_and_fetch_4"
            | "__sync_sub_and_fetch_8"
            | "__sync_sub_and_fetch_16"
            | "__sync_or_and_fetch_1"
            | "__sync_or_and_fetch_2"
            | "__sync_or_and_fetch_4"
            | "__sync_or_and_fetch_8"
            | "__sync_or_and_fetch_16"
            | "__sync_and_and_fetch_1"
            | "__sync_and_and_fetch_2"
            | "__sync_and_and_fetch_4"
            | "__sync_and_and_fetch_8"
            | "__sync_and_and_fetch_16"
            | "__sync_xor_and_fetch_1"
            | "__sync_xor_and_fetch_2"
            | "__sync_xor_and_fetch_4"
            | "__sync_xor_and_fetch_8"
            | "__sync_xor_and_fetch_16"
            | "__sync_nand_and_fetch_1"
            | "__sync_nand_and_fetch_2"
            | "__sync_nand_and_fetch_4"
            | "__sync_nand_and_fetch_8"
            | "__sync_nand_and_fetch_16" => {
                let func_name = if builtin_name.contains("_add_") {
                    "atomic_xadd_seqcst"
                } else if builtin_name.contains("_sub_") {
                    "atomic_xsub_seqcst"
                } else if builtin_name.contains("_or_") {
                    "atomic_or_seqcst"
                } else if builtin_name.contains("_xor_") {
                    "atomic_xor_seqcst"
                } else if builtin_name.contains("_nand_") {
                    "atomic_nand_seqcst"
                } else {
                    // We can't explicitly check for "_and_" since they all contain it
                    "atomic_and_seqcst"
                };

                let arg0 = self.convert_expr(ctx.used(), args[0], None)?;
                let arg1 = self.convert_expr(ctx.used(), args[1], None)?;
                let fetch_first = builtin_name.starts_with("__sync_fetch");
                arg0.and_then(|arg0| {
                    arg1.and_then(|arg1| {
                        self.convert_atomic_op(ctx, func_name, arg0, arg1, fetch_first)
                    })
                })
            }

            "__atomic_thread_fence"
            | "__atomic_signal_fence"
            | "__c11_atomic_thread_fence"
            | "__c11_atomic_signal_fence" => {
                let order = self.convert_expr(ctx.used(), args[0], None)?;
                let fence = if builtin_name.ends_with("_signal_fence") {
                    "compiler_fence"
                } else {
                    "fence"
                };
                order.and_then(|order| {
                    let order_pat = |value| mk().lit_pat(mk().int_lit(value, ""));
                    let mut arms = [
                        (mk().or_pat(vec![order_pat(1), order_pat(2)]), "Acquire"),
                        (order_pat(3), "Release"),
                        (order_pat(4), "AcqRel"),
                        (order_pat(5), "SeqCst"),
                    ]
                    .into_iter()
                    .map(|(pat, ordering)| {
                        let ordering = mk()
                            .abs_path_expr(vec!["core", "sync", "atomic", "Ordering", ordering]);
                        let func = mk().abs_path_expr(vec!["core", "sync", "atomic", fence]);
                        mk().arm(pat, None, mk().call_expr(func, vec![ordering]))
                    })
                    .collect::<Vec<_>>();
                    // Clang emits no fence for relaxed or unrecognized orders.
                    arms.push(mk().arm(mk().wild_pat(), None, mk().tuple_expr(vec![])));
                    self.convert_side_effects_expr(
                        ctx,
                        WithStmts::new_val(mk().match_expr(order, arms)),
                        "Builtin is not supposed to be used",
                    )
                })
            }

            "__sync_synchronize" => {
                self.use_feature("core_intrinsics");

                let atomic_func =
                    mk().abs_path_expr(vec!["core", "intrinsics", "atomic_fence_seqcst"]);
                let call_expr = mk().call_expr(atomic_func, vec![]);
                self.convert_side_effects_expr(
                    ctx,
                    WithStmts::new_val(call_expr),
                    "Builtin is not supposed to be used",
                )
            }

            "__sync_lock_test_and_set_1"
            | "__sync_lock_test_and_set_2"
            | "__sync_lock_test_and_set_4"
            | "__sync_lock_test_and_set_8"
            | "__sync_lock_test_and_set_16" => {
                self.use_feature("core_intrinsics");

                // Emit `atomic_xchg_acquire(arg0, arg1)`
                let atomic_func =
                    mk().abs_path_expr(vec!["core", "intrinsics", "atomic_xchg_acquire"]);
                let arg0 = self.convert_expr(ctx.used(), args[0], None)?;
                let arg1 = self.convert_expr(ctx.used(), args[1], None)?;
                arg0.and_then(|arg0| {
                    arg1.and_then(|arg1| {
                        let call_expr = mk().call_expr(atomic_func, vec![arg0, arg1]);
                        self.convert_side_effects_expr(
                            ctx,
                            WithStmts::new_val(call_expr),
                            "Builtin is not supposed to be used",
                        )
                    })
                })
            }

            "__sync_lock_release_1"
            | "__sync_lock_release_2"
            | "__sync_lock_release_4"
            | "__sync_lock_release_8"
            | "__sync_lock_release_16" => {
                self.use_feature("core_intrinsics");

                // Emit `atomic_store_release(arg0, 0)`
                let atomic_func =
                    mk().abs_path_expr(vec!["core", "intrinsics", "atomic_store_release"]);
                let arg0 = self.convert_expr(ctx.used(), args[0], None)?;
                arg0.and_then(|arg0| {
                    let zero = mk().lit_expr(mk().int_lit(0, ""));
                    let call_expr = mk().call_expr(atomic_func, vec![arg0, zero]);
                    self.convert_side_effects_expr(
                        ctx,
                        WithStmts::new_val(call_expr),
                        "Builtin is not supposed to be used",
                    )
                })
            }
            // There's currently no way to replicate this functionality in Rust, so we just
            // pass the ptr input param in its place.
            "__builtin_assume_aligned" => Ok(self.convert_expr(ctx.used(), args[0], None)?),
            // Skip over, there's no way to implement it in Rust
            "__builtin_unwind_init" => Ok(WithStmts::new_val(self.panic_or_err("no value"))),
            "__builtin_unreachable"
                if self.tcfg.emit_no_std
                    && self.ast_context.target.starts_with("x86_64-")
                    && self.ast_context.target.contains("-linux") =>
            {
                // In C, reaching this builtin is undefined. After a kernel
                // terminal asm instruction it is an optimizer directive, not
                // a request to add a Rust panic path.
                let function = mk().abs_path_expr(vec!["core", "hint", "unreachable_unchecked"]);
                self.convert_side_effects_expr(
                    ctx,
                    WithStmts::new_unsafe_val(mk().call_expr(function, vec![])),
                    "__builtin_unreachable does not produce a value",
                )
            }
            "__builtin_unreachable" => Ok(WithStmts::new(
                vec![mk().semi_stmt(mk().mac_expr(mk().mac::<Vec<TokenTree>>(
                    mk().path(vec!["unreachable"]),
                    vec![],
                    MacroDelimiter::Paren(Default::default()),
                )))],
                self.panic_or_err("unreachable stub"),
            )),

            "__builtin_rotateleft8"
            | "__builtin_rotateleft16"
            | "__builtin_rotateleft32"
            | "__builtin_rotateleft64" => self.convert_builtin_rotate(ctx, args, "rotate_left"),

            "__builtin_rotateright8"
            | "__builtin_rotateright16"
            | "__builtin_rotateright32"
            | "__builtin_rotateright64" => self.convert_builtin_rotate(ctx, args, "rotate_right"),

            _ => Err(format_translation_err!(
                self.ast_context.display_loc(src_loc),
                "Unimplemented builtin {}",
                builtin_name
            )),
        }
    }

    // This translation logic handles converting code that uses
    // https://gcc.gnu.org/onlinedocs/gcc/Integer-Overflow-Builtins.html
    fn convert_overflow_arith(
        &self,
        ctx: ExprContext,
        method_name: &str,
        args: &[CExprId],
    ) -> TranslationResult<WithStmts<Box<Expr>>> {
        let widths = self.unsigned_overflow_widths(args);
        let widen_to_output = widths.and_then(|(ty, lhs, rhs, output)| {
            (lhs <= output && rhs <= output && (lhs < output || rhs < output)).then_some(ty)
        });
        let narrow_from_u128 = widths.and_then(|(ty, lhs, rhs, output)| {
            ((lhs == 128 || rhs == 128) && output < 128).then_some(ty)
        });
        let exact_destination = if widen_to_output.is_none() && narrow_from_u128.is_none() {
            self.exact_overflow_destination(args, method_name)
        } else {
            None
        };
        let full_width = if widen_to_output.is_none()
            && narrow_from_u128.is_none()
            && exact_destination.is_none()
        {
            self.full_width_overflow_types(args)
        } else {
            None
        };
        let args = self.convert_exprs(ctx.used(), args, None)?;
        args.and_then(|args| {
            let [mut a, mut b, c]: [_; 3] = args
                .try_into()
                .map_err(|_| "`convert_overflow_arith` must have exactly 3 arguments")?;
            if let Some(output) = widen_to_output {
                let ty = self.convert_type(output)?;
                a = mk().cast_expr(a, ty.clone());
                b = mk().cast_expr(b, ty);
            }
            if let Some(output) = narrow_from_u128 {
                // In the unsigned domain, exceeding u128 (or going below
                // zero on subtraction) proves overflow for every smaller
                // unsigned result. The wrapped bits still provide the C
                // conversion's low bits, even when that wide operation overflows.
                let ty = self.convert_type(output)?;
                let method = mk().ident(method_name);
                let wide = mk().ident(self.renamer.borrow_mut().fresh());
                let wide_overflow = mk().ident(self.renamer.borrow_mut().fresh());
                let result = mk().ident(self.renamer.borrow_mut().fresh());
                let overflowed = mk().ident(self.renamer.borrow_mut().fresh());
                return Ok(WithStmts::new(
                    vec![
                        syn::parse_quote!(let (#wide, #wide_overflow) =
                            ((#a) as u128).#method((#b) as u128);),
                        syn::parse_quote!(let #result = #wide as #ty;),
                        syn::parse_quote!(let #overflowed = #wide_overflow || #result as u128 != #wide;),
                        syn::parse_quote!(*(#c) = #result;),
                    ],
                    mk().ident_expr(overflowed),
                ));
            }
            if let Some((output, unsigned_product, signed_output)) = exact_destination {
                let output_ty = self.convert_type(output)?;
                let wide_ty = mk().path_ty(vec![if unsigned_product { "u128" } else { "i128" }]);
                let method = syn::Ident::new(
                    match method_name {
                        "overflowing_add" => "wrapping_add",
                        "overflowing_sub" => "wrapping_sub",
                        "overflowing_mul" => "wrapping_mul",
                        _ => unreachable!("not a C overflow builtin"),
                    },
                    Span::call_site(),
                );
                let exact = mk().ident(self.renamer.borrow_mut().fresh());
                let result = mk().ident(self.renamer.borrow_mut().fresh());
                let overflowed = mk().ident(self.renamer.borrow_mut().fresh());
                let predicate: Expr = if unsigned_product && signed_output {
                    syn::parse_quote!((#result as #wide_ty != #exact) || #result < 0)
                } else {
                    syn::parse_quote!(#result as #wide_ty != #exact)
                };
                return Ok(WithStmts::new(
                    vec![
                        syn::parse_quote!(let #exact = ((#a) as #wide_ty).#method((#b) as #wide_ty);),
                        syn::parse_quote!(let #result = #exact as #output_ty;),
                        syn::parse_quote!(let #overflowed = #predicate;),
                        syn::parse_quote!(*(#c) = #result;),
                    ],
                    mk().ident_expr(overflowed),
                ));
            }
            if let Some(types) = full_width {
                return self.full_width_overflow_arith(method_name, [a, b, c], types);
            }
            let overflowing = mk().method_call_expr(a, method_name, vec![b]);
            let sum_name = self.renamer.borrow_mut().fresh();
            let over_name = self.renamer.borrow_mut().fresh();
            let overflow_let = mk().local_stmt(Box::new(mk().local(
                mk().tuple_pat(vec![
                    mk().ident_pat(&sum_name),
                    mk().ident_pat(over_name.clone()),
                ]),
                None,
                Some(overflowing),
            )));

            let out_assign = mk().assign_expr(
                mk().unary_expr(UnOp::Deref(Default::default()), c),
                mk().ident_expr(&sum_name),
            );

            Ok(WithStmts::new(
                vec![overflow_let, mk().expr_stmt(out_assign)],
                mk().ident_expr(over_name),
            ))
        })
    }

    // Widths for the unsigned-only paths. All three C types must be
    // recognized before steering away from ordinary same-type lowering.
    fn unsigned_overflow_widths(&self, args: &[CExprId]) -> Option<(CTypeId, u8, u8, u8)> {
        let target = &self.ast_context.target;
        if !target.starts_with("x86_64") || !target.contains("linux") {
            return None;
        }
        let [lhs, rhs, output] = *args else { return None };
        let ty = |expr: CExprId| self.ast_context.index(expr).kind.get_type();
        let width = |id| {
            use CTypeKind::*;
            match self.ast_context.resolve_type(id).kind {
                UChar | UInt8 => Some(8),
                UShort | UInt16 => Some(16),
                UInt | UInt32 => Some(32),
                ULongLong | UInt64 => Some(64),
                UInt128 => Some(128),
                _ => None,
            }
        };
        let lhs_width = width(ty(lhs)?)?;
        let rhs_width = width(ty(rhs)?)?;
        let output = self.ast_context.get_pointee_qual_type(ty(output)?)?.ctype;
        let output_width = width(output)?;
        Some((output, lhs_width, rhs_width, output_width))
    }

    // A wide signed intermediate holds exact addition, subtraction and any
    // mixed-sign product of operands of at most 64 bits. Two unsigned inputs
    // may need all 128 bits for multiplication. Never assume that first
    // converting a signed or too-wide input into the output type is lossless.
    fn exact_overflow_destination(
        &self,
        args: &[CExprId],
        method: &str,
    ) -> Option<(CTypeId, bool, bool)> {
        let target = &self.ast_context.target;
        if !target.starts_with("x86_64") || !target.contains("linux") {
            return None;
        }
        let [lhs, rhs, output] = *args else { return None };
        let ty = |expr: CExprId| self.ast_context.index(expr).kind.get_type();
        let lhs = self.ast_context.resolve_type_id(ty(lhs)?);
        let rhs = self.ast_context.resolve_type_id(ty(rhs)?);
        let output = self.ast_context.get_pointee_qual_type(ty(output)?)?.ctype;
        let result = self.ast_context.resolve_type_id(output);
        if lhs == result && rhs == result {
            return None; // Rust's same-type overflowing_* already has C semantics.
        }
        let signed = |id| {
            use CTypeKind::*;
            match self.ast_context.resolve_type(id).kind {
                SChar | Short | Int | Long | LongLong | Int8 | Int16 | Int32 | Int64
                | IntPtr | IntMax | SSize | PtrDiff => Some(true),
                UChar | UShort | UInt | ULong | ULongLong | UInt8 | UInt16 | UInt32
                | UInt64 | UIntPtr | UIntMax | Size => Some(false),
                _ => None,
            }
        };
        let lhs_signed = signed(lhs)?;
        let rhs_signed = signed(rhs)?;
        let output_signed = signed(result)?;
        let unsigned_product = !lhs_signed && !rhs_signed && method == "overflowing_mul";
        Some((output, unsigned_product, output_signed))
    }

    fn full_width_overflow_types(&self, args: &[CExprId]) -> Option<(CTypeId, bool, bool, bool)> {
        let target = &self.ast_context.target;
        if !target.starts_with("x86_64") || !target.contains("linux") {
            return None;
        }
        let [lhs, rhs, output] = *args else { return None };
        let ty = |expr: CExprId| self.ast_context.index(expr).kind.get_type();
        let lhs = self.ast_context.resolve_type_id(ty(lhs)?);
        let rhs = self.ast_context.resolve_type_id(ty(rhs)?);
        let output = self.ast_context.get_pointee_qual_type(ty(output)?)?.ctype;
        let result = self.ast_context.resolve_type_id(output);
        if lhs == result && rhs == result {
            return None; // Same-type overflow already uses the destination domain.
        }
        let shape = |id| {
            use CTypeKind::*;
            match self.ast_context.resolve_type(id).kind {
                Int128 => Some((true, true)),
                UInt128 => Some((false, true)),
                SChar | Short | Int | Long | LongLong | Int8 | Int16 | Int32 | Int64
                | IntPtr | IntMax | SSize | PtrDiff => Some((true, false)),
                UChar | UShort | UInt | ULong | ULongLong | UInt8 | UInt16 | UInt32
                | UInt64 | UIntPtr | UIntMax | Size => Some((false, false)),
                _ => None,
            }
        };
        let (lhs_signed, lhs_wide) = shape(lhs)?;
        let (rhs_signed, rhs_wide) = shape(rhs)?;
        let (output_signed, output_wide) = shape(result)?;
        (lhs_wide || rhs_wide || output_wide).then_some((output, lhs_signed, rhs_signed, output_signed))
    }

    fn full_width_overflow_arith(
        &self,
        method: &str,
        [lhs, rhs, out]: [Box<Expr>; 3],
        (output, lhs_signed, rhs_signed, output_signed): (CTypeId, bool, bool, bool),
    ) -> TranslationResult<WithStmts<Box<Expr>>> {
        let output_ty = self.convert_type(output)?;
        let lhs_bits = mk().ident(self.renamer.borrow_mut().fresh());
        let rhs_bits = mk().ident(self.renamer.borrow_mut().fresh());
        let value = mk().ident(self.renamer.borrow_mut().fresh());
        let overflowed = mk().ident(self.renamer.borrow_mut().fresh());

        // C operates on exact integers before converting to the result type.
        // Carry the sign separately: cancelling magnitudes can fit even when
        // converting either input to i128 first would change its value.
        let operation: Expr = if method == "overflowing_mul" {
            syn::parse_quote!({
                let (magnitude, carry) = lhs_magnitude.overflowing_mul(rhs_magnitude);
                (lhs_negative != rhs_negative, magnitude, carry)
            })
        } else {
            let subtract = match method {
                "overflowing_add" => false,
                "overflowing_sub" => true,
                _ => unreachable!("not a C overflow builtin"),
            };
            syn::parse_quote!({
                let rhs_negative = rhs_negative ^ #subtract;
                if lhs_negative == rhs_negative {
                    let (magnitude, carry) = lhs_magnitude.overflowing_add(rhs_magnitude);
                    (lhs_negative, magnitude, carry)
                } else if lhs_magnitude >= rhs_magnitude {
                    (lhs_negative, lhs_magnitude.wrapping_sub(rhs_magnitude), false)
                } else {
                    (rhs_negative, rhs_magnitude.wrapping_sub(lhs_magnitude), false)
                }
            })
        };
        let negative_limit: Expr = if output_signed {
            syn::parse_quote!((<#output_ty>::MIN as ::core::primitive::u128).wrapping_neg())
        } else {
            syn::parse_quote!(0)
        };
        Ok(WithStmts::new(
            vec![
                syn::parse_quote! {
                    let (#value, #overflowed) = {
                        // Both operand expressions are captured before introducing
                        // any of the internal sign/magnitude temporary variables.
                        let #lhs_bits = (#lhs) as ::core::primitive::u128;
                        let #rhs_bits = (#rhs) as ::core::primitive::u128;
                        let lhs_negative = #lhs_signed && (#lhs_bits as ::core::primitive::i128) < 0;
                        let rhs_negative = #rhs_signed && (#rhs_bits as ::core::primitive::i128) < 0;
                        let lhs_magnitude = if lhs_negative { #lhs_bits.wrapping_neg() } else { #lhs_bits };
                        let rhs_magnitude = if rhs_negative { #rhs_bits.wrapping_neg() } else { #rhs_bits };
                        let (negative, magnitude, carry) = #operation;
                        let limit = if negative { #negative_limit } else { <#output_ty>::MAX as ::core::primitive::u128 };
                        let bits = if negative { magnitude.wrapping_neg() } else { magnitude };
                        (bits as #output_ty, carry || magnitude > limit)
                    };
                },
                syn::parse_quote!(*(#out) = #value;),
            ],
            mk().ident_expr(overflowed),
        ))
    }

    /// Converts a `__builtin_{mem|str}*` use by calling the equivalent libc fn.
    fn convert_libc_fns(
        &self,
        builtin_name: &str,
        ctx: ExprContext,
        args: &[CExprId],
        arg_types: &[LibcFnArgType],
    ) -> TranslationResult<WithStmts<Box<Expr>>> {
        let name = &builtin_name[10..];
        self.use_crate(ExternCrate::Libc);
        let mem = mk().abs_path_expr(vec!["libc", name]);
        let args = self.convert_exprs(ctx.used(), args, None)?;
        args.and_then(|args| {
            if args.len() != arg_types.len() {
                // This should not generally happen, as the C frontend checks these first
                Err(err_msg(format!(
                    "wrong number of arguments for {}: expected {}, found {}",
                    builtin_name,
                    arg_types.len(),
                    args.len()
                ))
                .context(TranslationErrorKind::Generic))?
            }
            let args_casted = args
                .into_iter()
                .zip(arg_types)
                .map(|(arg, &ty)| {
                    if ty == LibcFnArgType::Size {
                        self.use_crate(ExternCrate::Libc);
                        mk().cast_expr(arg, mk().abs_path_ty(vec!["libc", "size_t"]))
                    } else {
                        arg
                    }
                })
                .collect::<Vec<_>>();
            let mem_expr = mk().call_expr(mem, args_casted);

            if ctx.is_used() {
                Ok(WithStmts::new_val(mem_expr))
            } else {
                Ok(WithStmts::new(
                    vec![mk().semi_stmt(mem_expr)],
                    self.panic_or_err(&format!("__builtin_{} not used", name)),
                ))
            }
        })
    }
}

#[cfg(test)]
mod alloca_pointer_regression_tests {
    use super::*;

    #[test]
    fn builtin_alloca_pointer_is_mut_void_pointer() {
        let expr = cast_alloca_to_void_ptr(mk().ident_expr("allocation"));
        let Expr::Cast(cast) = *expr else {
            panic!("expected an explicit pointer cast");
        };
        let Type::Ptr(ptr_ty) = *cast.ty else {
            panic!("expected pointer target type");
        };
        let Type::Path(path_ty) = *ptr_ty.elem else {
            panic!("expected C void pointer target");
        };
        assert_eq!(path_ty.path.segments.last().unwrap().ident, "c_void");
    }
}
