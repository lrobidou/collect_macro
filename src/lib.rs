use proc_macro::TokenStream;
use quote::quote;
use syn::{Expr, ExprTuple, parse_macro_input};

#[proc_macro]
pub fn collect(input: TokenStream) -> TokenStream {
    // Parse as a general expression
    let expr = parse_macro_input!(input as Expr);

    // Match it as a tuple
    let tuple = match expr {
        Expr::Tuple(ExprTuple { elems, .. }) => elems,
        _ => panic!("Expected a tuple as input, e.g., (N, func, args...)"),
    };

    if tuple.len() < 2 {
        panic!("Expected at least 2 elements: N, func, ...args");
    }

    // First element is N
    let n = match &tuple[0] {
        Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Int(i),
            ..
        }) => i.base10_parse::<usize>().unwrap(),
        _ => panic!("First argument must be an integer literal"),
    };

    // Second element is the function
    let func = &tuple[1];

    // Remaining arguments
    let func_args: Vec<_> = tuple.iter().skip(2).collect();

    // Generate array
    let elements: Vec<_> = (0..n)
        .map(|i| {
            let i = i + 1;
            quote! { #func::<#i>(#(#func_args),*) }
        })
        .collect();

    let expanded = quote! { [ #(#elements),* ] };
    expanded.into()
}
