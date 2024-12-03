use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Attribute, ItemFn, LitStr};

#[proc_macro_attribute]
pub fn generate_docs(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemFn);

    let func_name = input.sig.ident.to_string();

    let docs = input
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("doc"))
        .filter_map(extract_doc_comment)
        .collect::<Vec<_>>()
        .join("\n");

    let output_dir = std::path::Path::new("docs");
    let output_file = output_dir.join(format!("{}.md", func_name));

    if !output_dir.exists() {
        std::fs::create_dir_all(output_dir).expect("Failed to create documentation directory");
    }

    if !docs.is_empty() {
        std::fs::write(&output_file, docs).expect("Failed to write documentation file");
    } else {
        eprintln!("Warning: No documentation found for function '{}'", func_name);
    }

    let output = quote! {
        #input
    };

    output.into()
}

fn extract_doc_comment(attr: &Attribute) -> Option<String> {
    attr.parse_args::<LitStr>().ok().map(|lit| lit.value())
}
