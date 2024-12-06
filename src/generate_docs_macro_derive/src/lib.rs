use proc_macro::TokenStream;
use quote::quote;
use serde_json::Value;
use std::{
    fs::{self, File},
    io::Write,
};
use syn::{parse_macro_input, Attribute, ItemFn, Lit, Meta, MetaNameValue};

#[proc_macro_attribute]
pub fn generate_docs(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut debug_log = String::new();

    let input = parse_macro_input!(item as ItemFn);
    debug_log.push_str(&format!("Processing function: {}\n", input.sig.ident));

    let func_name = input.sig.ident.to_string();
    debug_log.push_str(&format!("Function name: {}\n", func_name));

    let docs = input
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("doc"))
        .filter_map(extract_doc_string)
        .map(|doc| doc.trim().to_string())
        .collect::<Vec<_>>()
        .join("\n");

    debug_log.push_str(&format!("Combined Docs:\n{}\n", docs));

    let mut description = String::new();
    let mut parameters = Vec::new();
    let mut return_type = String::new();
    let mut version = String::new();

    let mut current_section = None;

    for line in docs.lines().map(str::trim) {
        debug_log.push_str(&format!("Processing line: {}\n", line));
        if line.starts_with("## ") {
            current_section = Some(line.trim_start_matches("## ").to_string());
            debug_log.push_str(&format!("Detected section: {:?}\n", current_section));
        } else if let Some(section) = &current_section {
            match section.as_str() {
                "Description" => description.push_str(line.trim_start_matches("/// ").trim()),
                "Parameters" => {
                    if line.starts_with("-") {
                        let param_line = line.trim_start_matches("-").trim();
                        parameters.push(param_line.to_string());
                        debug_log.push_str(&format!("Parameter line: {}\n", param_line));
                    }
                }
                "Returns" => {
                    return_type = line.trim_start_matches("/// ").trim().to_string();
                }
                "Version" => {
                    version = line.trim_start_matches("/// ").trim().to_string();
                }
                _ => {}
            }
        }
    }

    debug_log.push_str(&format!(
        "Parsed Sections:\nDescription: {}\nParameters: {:?}\nReturn Type: {}\nVersion: {}\n",
        description, parameters, return_type, version
    ));

    let parameter_objects: Vec<_> = parameters
        .iter()
        .map(|param| {
            let parts: Vec<&str> = param.split(':').map(str::trim).collect();
            debug_log.push_str(&format!("Parsing parameter: {:?}\n", parts));

            if parts.len() >= 2 {
                let name_type: Vec<&str> = parts[0].split('`').collect();
                if name_type.len() == 3 {
                    let name = name_type[1];
                    let data_type = name_type[2];
                    let description = parts[1..].join(": ");
                    serde_json::json!({
                        "name": name,
                        "data_type": data_type,
                        "description": description
                    })
                } else {
                    debug_log.push_str("Malformed parameter line detected\n");
                    serde_json::json!({ "error": "Malformed parameter line" })
                }
            } else {
                debug_log.push_str("Malformed parameter line detected\n");
                serde_json::json!({ "error": "Malformed parameter line" })
            }
        })
        .collect();

    debug_log.push_str(&format!(
        "Final Parameter Objects: {:?}\n",
        parameter_objects
    ));

    let function_doc = serde_json::json!({
        "name": func_name,
        "description": description,
        "parameters": parameter_objects,
        "return_type": return_type,
        "version": version,
    });

    debug_log.push_str(&format!("Function Doc JSON: {}\n", function_doc));

    let file_path = "src/resource_serde/src/functions/function_docs.json";

    let mut existing_docs = if fs::metadata(file_path).is_ok() {
        let file_content = fs::read_to_string(file_path).unwrap_or_else(|_| "[]".to_string());
        serde_json::from_str::<Vec<Value>>(&file_content).unwrap_or_else(|_| vec![])
    } else {
        Vec::new()
    };

    debug_log.push_str(&format!(
        "Existing Docs in JSON File: {:?}\n",
        existing_docs
    ));

    let mut updated = false;
    for doc in &mut existing_docs {
        if doc["name"] == func_name {
            if *doc == function_doc {
                debug_log
                    .push_str("Function already exists with matching details. Skipping write.\n");
                write_debug_log(&debug_log);
                return quote!(#input).into();
            } else {
                debug_log.push_str("Function exists but details differ. Updating.\n");
                *doc = function_doc.clone();
                updated = true;
                break;
            }
        }
    }

    if !updated {
        debug_log.push_str("Function does not exist. Adding to JSON file.\n");
        existing_docs.push(function_doc);
    }

    let mut file = File::create(file_path).expect("Failed to create JSON file");
    file.write_all(
        serde_json::to_string_pretty(&existing_docs)
            .unwrap()
            .as_bytes(),
    )
    .expect("Failed to write to JSON file");

    debug_log.push_str("Updated JSON file successfully.\n");

    write_debug_log(&debug_log); 

    let output = quote! {
        #input
    };

    output.into()
}

fn write_debug_log(log: &str) {
    std::fs::write("debug.log", log).expect("Failed to write debug log");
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
