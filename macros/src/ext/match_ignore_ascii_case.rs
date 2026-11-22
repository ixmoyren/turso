use quote::quote;
use std::collections::BTreeMap;

use proc_macro::TokenStream;
use syn::{parse_macro_input, spanned::Spanned, Arm, Expr, ExprMatch, Lit, Pat};

pub fn match_ignore_ascci_case(input: TokenStream) -> TokenStream {
    let match_block = parse_macro_input!(input as ExprMatch);
    if match_block.arms.is_empty() {
        return syn::Error::new(
            match_block.span(),
            "expected at least one arm with literal string/byte/bytes/char",
        )
        .to_compile_error()
        .into();
    }
    /// The parts of a match arm that the generated match contains. Syn 3 stores
    /// an arm's `if` guard inside the pattern, so the pattern is split here.
    #[derive(Clone)]
    struct ArmParts {
        guard: Option<Box<Expr>>,
        body: Box<Expr>,
    }

    fn split_arm(arm: &Arm) -> (&Pat, ArmParts) {
        let (pat, guard) = match &arm.pat {
            Pat::Guard(guarded) => (guarded.pat.as_ref(), Some(guarded.guard.clone())),
            pat => (pat, None),
        };
        (
            pat,
            ArmParts {
                guard,
                body: arm.body.clone(),
            },
        )
    }

    let mut arms: Vec<(Vec<u8>, ArmParts)> = Vec::with_capacity(match_block.arms.len());
    let mut fallback_arm: Option<ArmParts> = None;
    for arm in &match_block.arms {
        let (pat, parts) = split_arm(arm);
        match pat {
            Pat::Lit(lit) => match &lit.lit {
                Lit::ByteStr(bs) => {
                    arms.push((bs.value().to_ascii_uppercase(), parts));
                }
                _ => {
                    return syn::Error::new(
                        pat.span().span(),
                        "expected literal string/byte/bytes/char",
                    )
                    .to_compile_error()
                    .into();
                }
            },
            Pat::Wild(_) => {
                fallback_arm = Some(parts);
            }
            Pat::Or(or) => {
                for case in &or.cases {
                    match case {
                        Pat::Lit(lit) => match &lit.lit {
                            Lit::ByteStr(bs) => {
                                arms.push((bs.value().to_ascii_uppercase(), parts.clone()));
                            }
                            _ => {
                                return syn::Error::new(
                                    pat.span().span(),
                                    "expected literal string/byte/bytes/char",
                                )
                                .to_compile_error()
                                .into();
                            }
                        },
                        _ => {
                            return syn::Error::new(
                                pat.span().span(),
                                "expected literal string/byte/bytes/char",
                            )
                            .to_compile_error()
                            .into();
                        }
                    }
                }
            }
            _b => {
                return syn::Error::new(
                    pat.span().span(),
                    "expected literal string/byte/bytes/char",
                )
                .to_compile_error()
                .into();
            }
        }
    }

    struct PathEntry {
        result: Option<ArmParts>,
        sub_entries: BTreeMap<u8, Box<PathEntry>>,
    }

    let mut paths = Box::new(PathEntry {
        result: None,
        sub_entries: BTreeMap::new(),
    });

    for (keyword_b, arm) in arms.drain(..) {
        let mut current = &mut paths;

        for b in keyword_b {
            current = current.sub_entries.entry(b).or_insert_with(|| {
                Box::new(PathEntry {
                    result: None,
                    sub_entries: BTreeMap::new(),
                })
            });
        }

        assert!(current.result.is_none());
        current.result = Some(arm);
    }

    fn write_entry(
        idx: usize,
        var_name: proc_macro2::TokenStream,
        fallback_arm: Option<ArmParts>,
        entry: &PathEntry,
    ) -> proc_macro2::TokenStream {
        let eof_handle = if let Some(ref result) = entry.result {
            let guard = if let Some(expr) = &result.guard {
                quote! { if #expr }
            } else {
                quote! {}
            };
            let body = &result.body;
            quote! { None #guard => { #body } }
        } else {
            quote! {}
        };

        let fallback_handle = if let Some(ref result) = fallback_arm {
            let body = &result.body;
            quote! { _ => { #body } }
        } else {
            quote! {}
        };

        let mut arms = Vec::with_capacity(entry.sub_entries.len());
        for (&b, sub_entry) in &entry.sub_entries {
            let sub_match = write_entry(idx + 1, var_name.clone(), fallback_arm.clone(), sub_entry);
            if b.is_ascii_alphabetic() {
                let b_lower = b.to_ascii_lowercase();
                arms.push(quote! { Some(#b) | Some(#b_lower) => #sub_match });
            } else {
                arms.push(quote! { Some(#b) => #sub_match });
            }
        }

        quote! { match #var_name.get(#idx) {
            #eof_handle
            #(#arms)*
            #fallback_handle
        } }
    }

    let expr = match_block.expr;
    TokenStream::from(write_entry(0, quote! { #expr }, fallback_arm, &paths))
}
