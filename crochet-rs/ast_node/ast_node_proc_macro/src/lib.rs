use proc_macro::TokenStream;
use quote::quote;
use std::collections::BTreeMap;
use syn::{
    Data, DeriveInput, Ident, Token, bracketed, parse::Parse, parse::ParseStream,
    parse_macro_input, punctuated::Punctuated,
};

// Parser for `Parent = [Child1, Child2]` inside `#[ast_enum(...)]`
struct AstEnumDef {
    parent: Ident,
    children: Punctuated<Ident, Token![,]>,
}

impl Parse for AstEnumDef {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let parent: Ident = input.parse()?;
        input.parse::<Token![=]>()?;
        let content;
        bracketed!(content in input);
        let children = content.parse_terminated(Ident::parse, Token![,])?;
        Ok(Self { parent, children })
    }
}

#[proc_macro_derive(GenerateAst, attributes(ast_node, ast_enum))]
pub fn generate_ast(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let enum_name = &input.ident;

    let Data::Enum(data_enum) = &input.data else {
        panic!("GenerateAst can only be derived on enums");
    };

    let mut struct_defs = Vec::new();
    // Maps GroupEnumIdent -> Vec<MemberTypeIdent>
    let mut enum_groups: BTreeMap<Ident, Vec<Ident>> = BTreeMap::new();

    // Parse top-level `#[ast_enum(Parent = [Child1, Child2])]` attributes
    for attr in &input.attrs {
        if attr.path().is_ident("ast_enum") {
            let def: AstEnumDef = attr
                .parse_args()
                .expect("Expected #[ast_enum(Parent = [Child1, Child2])]");
            enum_groups
                .entry(def.parent)
                .or_default()
                .extend(def.children);
        }
    }

    // Parse variants and their `#[ast_node]` / `#[ast_node(enum = ...)]` attributes
    for variant in &data_enum.variants {
        let mut is_ast_node = false;
        let mut target_enums = Vec::new();

        for attr in &variant.attrs {
            if attr.path().is_ident("ast_node") {
                is_ast_node = true;
                let _ = attr.parse_nested_meta(|meta| {
                    if meta.path.is_ident("enum") {
                        let value = meta.value()?;
                        target_enums.push(value.parse::<Ident>()?);
                    }
                    Ok(())
                });
            }
        }

        if !is_ast_node {
            continue;
        }

        let variant_ident = &variant.ident;
        let docs = variant.attrs.iter().filter(|a| a.path().is_ident("doc"));

        struct_defs.push(quote! {
            #(#docs)*
            #[derive(Debug, Clone, PartialEq, Eq)]
            pub struct #variant_ident(pub cstree::syntax::ResolvedNode<#enum_name>);

            impl ::ast_node::AstNode<#enum_name> for #variant_ident {
                fn can_cast(token: #enum_name) -> bool {
                    token == #enum_name::#variant_ident
                }

                fn cast(node: &cstree::syntax::ResolvedNode<#enum_name>) -> Option<Self> {
                    if Self::can_cast(node.kind()) {
                        Some(Self(node.clone()))
                    } else {
                        None
                    }
                }

                fn node(&self) -> &cstree::syntax::ResolvedNode<#enum_name> {
                    &self.0
                }
            }
        });

        for group_ident in target_enums {
            enum_groups
                .entry(group_ident)
                .or_default()
                .push(variant_ident.clone());
        }
    }

    // Generate all grouped AST enums (works identically for structs AND sub-enums!)
    let enum_defs = enum_groups.iter().map(|(group_ident, members)| {
        quote! {
            #[derive(Debug, Clone, PartialEq, Eq)]
            pub enum #group_ident {
                #(#members(#members)),*
            }

            impl ::ast_node::AstNode<#enum_name> for #group_ident {
                fn can_cast(token: #enum_name) -> bool {
                    false #(|| <#members as ::ast_node::AstNode<#enum_name>>::can_cast(token))*
                }

                fn cast(node: &cstree::syntax::ResolvedNode<#enum_name>) -> Option<Self> {
                    #(
                        if let Some(inner) = <#members as ::ast_node::AstNode<#enum_name>>::cast(node) {
                            return Some(Self::#members(inner));
                        }
                    )*
                    None
                }

                fn node(&self) -> &cstree::syntax::ResolvedNode<#enum_name> {
                    match self {
                        #(Self::#members(inner) => inner.node()),*
                    }
                }
            }
        }
    });

    let expanded = quote! {
        #(#struct_defs)*
        #(#enum_defs)*
    };

    TokenStream::from(expanded)
}
