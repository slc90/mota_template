//! 游戏事件的可见性和条件、行为、对象的参数描述。

use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Error, Fields, LitStr, Result, parse_macro_input};

/// 只在消息上显式给出 viewer 名称时展示该事件。
#[proc_macro_derive(GameEvent, attributes(viewer))]
pub fn game_event(input: TokenStream) -> TokenStream {
    derive(input, Kind::Message)
}

/// 注册地图对象标记的类型与显示名称。
#[proc_macro_derive(EventTarget, attributes(viewer))]
pub fn event_target(input: TokenStream) -> TokenStream {
    derive(input, Kind::Target)
}

/// 为判定生成带参数的描述。
#[proc_macro_derive(Condition, attributes(viewer))]
pub fn condition(input: TokenStream) -> TokenStream {
    derive(input, Kind::Description)
}

/// 为行为生成带参数的描述。
#[proc_macro_derive(Action, attributes(viewer))]
pub fn action(input: TokenStream) -> TokenStream {
    derive(input, Kind::Description)
}

enum Kind {
    Message,
    Target,
    Description,
}

fn derive(input: TokenStream, kind: Kind) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(input, kind)
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

fn expand(input: DeriveInput, kind: Kind) -> Result<proc_macro2::TokenStream> {
    let mut attrs = input.attrs.iter().filter(|a| a.path().is_ident("viewer"));
    let label = attrs.next().map(|a| a.parse_args::<LitStr>()).transpose()?;
    if let Some(attr) = attrs.next() {
        return Err(Error::new_spanned(attr, "只能指定一个展示名称"));
    }
    if let Some(text) = &label
        && text.value().trim().is_empty()
    {
        return Err(Error::new_spanned(text, "展示名称不能为空"));
    }
    let name = input.ident;
    let (imp, ty, clause) = input.generics.split_for_impl();
    match kind {
        Kind::Message => {
            let title = label.map(|s| quote!(Some(#s))).unwrap_or(quote!(None));
            Ok(quote! {
                impl #imp ::mota_event::GameEvent for #name #ty #clause {
                    const TITLE: Option<&'static str>=#title;
                }
            })
        }
        Kind::Target => {
            if !input.generics.params.is_empty() {
                return Err(Error::new_spanned(name, "事件目标必须是具体组件类型"));
            }
            let title = label
                .map(|s| quote!(#s))
                .unwrap_or(quote!(stringify!(#name)));
            Ok(quote! {
                impl ::std::fmt::Display for #name {
                    fn fmt(&self, f:&mut ::std::fmt::Formatter<'_>)->::std::fmt::Result{f.write_str(#title)}
                }
                impl ::mota_event::EventTarget for #name {}
                ::mota_event::inventory::submit!{::mota_event::TargetRegistration::of::<#name>(#title)}
            })
        }
        Kind::Description => {
            let body = if let Some(label) = label {
                let Data::Struct(s) = input.data else {
                    return Err(Error::new_spanned(name, "条件或行为须为结构体"));
                };
                match s.fields {
                    Fields::Unit => quote!(String::from(#label)),
                    Fields::Unnamed(fields) => {
                        let indices = (0..fields.unnamed.len()).map(syn::Index::from);
                        quote!(format!(#label,#(&self.#indices),*))
                    }
                    Fields::Named(fields) => {
                        let fields = fields
                            .named
                            .iter()
                            .filter_map(|f| f.ident.as_ref())
                            .filter(|ident| label.value().contains(&format!("{{{ident}}}")));
                        quote!(format!(#label,#(#fields=&self.#fields),*))
                    }
                }
            } else {
                quote!(String::from(stringify!(#name)))
            };
            Ok(quote! {
                impl #imp ::mota_event::Describe for #name #ty #clause{
                    fn describe(&self)->String{#body}
                }
            })
        }
    }
}
