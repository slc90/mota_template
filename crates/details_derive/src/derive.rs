//! 为数据库组件生成详情读取代码和自动注册项。

use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Error, LitStr, Result, parse_macro_input};

/// 为非泛型组件派生详情接口。标记字段须实现 `Display`。
#[proc_macro_derive(ViewerDetails, attributes(viewer))]
pub fn derive_viewer_details(input: TokenStream) -> TokenStream {
    expand(parse_macro_input!(input as DeriveInput))
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

fn expand(input: DeriveInput) -> Result<proc_macro2::TokenStream> {
    let name = input.ident;
    let Data::Struct(data) = input.data else {
        return Err(Error::new_spanned(name, "ViewerDetails 只能用于结构体"));
    };
    if !input.generics.params.is_empty() {
        return Err(Error::new_spanned(
            input.generics,
            "自动注册需要具体的组件类型",
        ));
    }
    if let Some(attr) = input.attrs.iter().find(|a| a.path().is_ident("viewer")) {
        return Err(Error::new_spanned(attr, "请将 viewer 标记写在字段上"));
    }
    let mut rows = Vec::new();
    for (member, field) in data.fields.members().zip(&data.fields) {
        let mut attrs = field.attrs.iter().filter(|a| a.path().is_ident("viewer"));
        let Some(attr) = attrs.next() else { continue };
        if let Some(extra) = attrs.next() {
            return Err(Error::new_spanned(extra, "同一字段只能标记一次 viewer"));
        }
        let label = attr.parse_args::<LitStr>()?;
        if label.value().trim().is_empty() {
            return Err(Error::new_spanned(label, "详情名称不能为空"));
        }
        rows.push(quote! {
            output.push((#label, ::std::string::ToString::to_string(&self.#member)));
        });
    }
    Ok(quote! {
        impl ::mota_details::ViewerDetails for #name {
            fn append(&self, output: &mut ::mota_details::Details) {
                #(#rows)*
            }
        }
        ::mota_details::inventory::submit! {
            ::mota_details::Registration::of::<#name>()
        }
    })
}
