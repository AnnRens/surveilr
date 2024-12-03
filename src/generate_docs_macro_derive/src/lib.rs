use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn};
use std::{path::Path, fs};

#[proc_macro_attribute]
pub fn generate_docs(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemFn);

    let docs = input
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("doc"))
        .filter_map(|attr| {
            attr.parse_args_with(
                syn::punctuated::Punctuated::<syn::LitStr, syn::token::Comma>::parse_terminated,
            )
            .ok()
        })
        .flat_map(|lit_strs| lit_strs.into_iter())
        .map(|lit_str| lit_str.value())
        .collect::<Vec<_>>()
        .join("\n");

    let func_name = input.sig.ident.to_string();

    let output_dir = Path::new("docs");
    let output_file = output_dir.join(format!("{}.md", func_name));

    if !output_dir.exists() {
        fs::create_dir_all(output_dir).expect("Failed to create documentation directory");
    }

    fs::write(output_file, docs).expect("Failed to write documentation file");


    let output = quote! {
        #input
    };

    output.into()
}
