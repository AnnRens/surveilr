use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Attribute, Expr, ItemFn, Lit, Meta, MetaNameValue};

#[proc_macro_attribute]
pub fn generate_docs(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemFn);

    let func_name = input.sig.ident.to_string();

    let docs = input
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("doc"))
        .filter_map(|attr| {
            if let Some(doc) = extract_doc_string(attr) {
                Some(doc)
            } else {
                std::fs::write(
                    "debug.log",
                    format!("Failed to process attribute: {:?}", attr),
                )
                .ok();
                None
            }
        })
        .collect::<Vec<_>>()
        .join("\n");

    // let debug_info = format!(
    //     "Function: {}\nAttributes:\n{:?}\nExtracted Docs:\n{}\n",
    //     func_name, input.attrs, docs
    // );
    // std::fs::write("debug.log", debug_info).ok();

    let output_dir = std::path::Path::new("support/docs/surveilr-functions");
    let output_file = output_dir.join(format!("{}.md", func_name));

    if !output_dir.exists() {
        std::fs::create_dir_all(output_dir).expect("Failed to create documentation directory");
    }

    if !docs.is_empty() {
        std::fs::write(&output_file, docs).expect("Failed to write documentation file");
    } else {
        eprintln!(
            "Warning: No documentation found for function '{}'",
            func_name
        );
    }

    let output = quote! {
        #input
    };

    output.into()
}


fn extract_doc_string(attr: &Attribute) -> Option<String> {
    if let Meta::NameValue(MetaNameValue {
        value: Expr::Lit(expr_lit),
        ..
    }) = &attr.meta
    {
        if let Lit::Str(lit_str) = &expr_lit.lit {
            return Some(lit_str.value());
        }
    }
    None
}

