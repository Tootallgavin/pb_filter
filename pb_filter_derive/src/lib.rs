use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{parse_macro_input, Data, DeriveInput, Fields, LitStr};

#[proc_macro_derive(PbFilter, attributes(pb, serde))]
pub fn derive_pb_filter(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let ident = input.ident;

    if !input.generics.params.is_empty() {
        return syn::Error::new_spanned(
            input.generics,
            "PbFilter does not support generics yet (keep model structs non-generic).",
        )
        .to_compile_error()
        .into();
    }

    let filter_type_ident = format_ident!("{}Filter", ident);
    let filter_const_ident = filter_type_ident.clone(); // value namespace != type namespace

    let fields = match input.data {
        Data::Struct(s) => s.fields,
        _ => {
            return syn::Error::new_spanned(ident, "PbFilter can only be derived for structs.")
                .to_compile_error()
                .into()
        }
    };

    let named = match fields {
        Fields::Named(n) => n.named,
        _ => {
            return syn::Error::new_spanned(
                ident,
                "PbFilter requires a struct with named fields (no tuple/unit structs).",
            )
            .to_compile_error()
            .into()
        }
    };

    let mut field_defs = Vec::new();
    let mut field_inits = Vec::new();

    for f in named {
        let field_ident = match f.ident {
            Some(i) => i,
            None => continue,
        };

        let mut pb_skip = false;
        let mut pb_override: Option<String> = None;
        let mut serde_rename: Option<String> = None;

        for a in &f.attrs {
            if a.path().is_ident("pb") {
                let _ = a.parse_nested_meta(|meta| {
                    if meta.path.is_ident("skip") {
                        pb_skip = true;
                        return Ok(());
                    }
                    if meta.path.is_ident("name") || meta.path.is_ident("path") {
                        let v: LitStr = meta.value()?.parse()?;
                        pb_override = Some(v.value());
                        return Ok(());
                    }
                    Ok(())
                });
            } else if a.path().is_ident("serde") {
                let _ = a.parse_nested_meta(|meta| {
                    if meta.path.is_ident("rename") {
                        let v: LitStr = meta.value()?.parse()?;
                        serde_rename = Some(v.value());
                    }
                    Ok(())
                });
            }
        }

        if pb_skip {
            continue;
        }

        let field_ty = f.ty;

        let field_name = pb_override
            .or(serde_rename)
            .unwrap_or_else(|| field_ident.to_string());

        field_defs.push(quote! {
            pub #field_ident: ::pb_filter::Field<#field_ty>
        });

        field_inits.push(quote! {
            #field_ident: ::pb_filter::Field::new(#field_name)
        });
    }

    let expanded = quote! {
        #[derive(Clone, Copy, Debug)]
        pub struct #filter_type_ident {
            #( #field_defs, )*
        }

        #[allow(non_upper_case_globals)]
        pub const #filter_const_ident: #filter_type_ident = #filter_type_ident {
            #( #field_inits, )*
        };
    };

    expanded.into()
}
