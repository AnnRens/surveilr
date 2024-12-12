use proc_macro::TokenStream;
use quote::quote;
use serde_json::{json, Value};
use std::{fs, fs::File, io::Write};
use syn::{parse_macro_input, Attribute, ItemFn, Lit, Meta, MetaNameValue};

#[proc_macro_attribute]
pub fn generate_extension_docs(_attr: TokenStream, item: TokenStream) -> TokenStream {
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
                eprintln!("Warning: Failed to process attribute: {:?}", attr);
                None
            }
        })
        .collect::<Vec<_>>()
        .join("\n");

    let mut extension_url = String::new();
    let mut doc_url = String::new();
    let mut description = String::new();
    let mut version = String::new();

    for line in docs.lines() {
        if line.trim_start().starts_with("url:") {
            extension_url = line
                .trim_start()
                .trim_start_matches("url:")
                .trim()
                .to_string();
        } else if line.trim_start().starts_with("doc:") {
            doc_url = line
                .trim_start()
                .trim_start_matches("doc:")
                .trim()
                .to_string();
        }  else if line.trim_start().starts_with("version:") {
            version = line
                .trim_start()
                .trim_start_matches("version:")
                .trim()
                .to_string();
        } else {
            description.push_str(line.trim_start_matches("/// ").trim());
            description.push('\n');
        }
    }

    if !doc_url.is_empty() {
        match fetch_markdown(&doc_url) {
            Ok(markdown) => description.push_str(&markdown),
            Err(err) => {
                eprintln!(
                    "Warning: Failed to fetch markdown from {}: {}",
                    doc_url, err
                );
            }
        }
    }

    let extension_doc = json!({
        "name": func_name,
        "url": extension_url,
        "version": version,
        "description": description.trim()
    });

    let file_path = "src/resource_serde/src/functions/extension_docs.json";

    let mut existing_docs = if fs::metadata(file_path).is_ok() {
        let file_content = fs::read_to_string(file_path).unwrap_or_else(|_| "[]".to_string());
        serde_json::from_str::<Vec<Value>>(&file_content).unwrap_or_else(|_| vec![])
    } else {
        Vec::new()
    };

    let mut updated = false;
    for doc in &mut existing_docs {
        if doc["name"] == func_name {
            if *doc == extension_doc {
                return TokenStream::from(quote!(#input));
            } else {
                *doc = extension_doc.clone();
                updated = true;
                break;
            }
        }
    }

    if !updated {
        existing_docs.push(extension_doc);
    }

    let mut file = File::create(file_path).expect("Failed to create JSON file");
    file.write_all(
        serde_json::to_string_pretty(&existing_docs)
            .unwrap()
            .as_bytes(),
    )
    .expect("Failed to write to JSON file");

    TokenStream::from(quote!(#input))
}

fn extract_doc_string(attr: &Attribute) -> Option<String> {
    if let Meta::NameValue(MetaNameValue {
        value: syn::Expr::Lit(expr_lit),
        ..
    }) = &attr.meta
    {
        if let Lit::Str(lit_str) = &expr_lit.lit {
            return Some(lit_str.value());
        }
    }
    None
}

/// Fetches the markdown content from a URL
fn fetch_markdown(url: &str) -> Result<String, String> {
    let response = reqwest::blocking::get(url).map_err(|err| err.to_string())?;
    if response.status().is_success() {
        response.text().map_err(|err| err.to_string())
    } else {
        Err(format!("HTTP Error: {}", response.status()))
    }
}
