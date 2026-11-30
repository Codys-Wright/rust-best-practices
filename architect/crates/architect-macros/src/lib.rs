//! `#[service]`: see the `architect` crate for what it generates.

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{format_ident, quote};
use syn::{
    FnArg, Ident, ItemTrait, Lifetime, Pat, ReturnType, Signature, TraitItem, Type, TypeReference,
    parse::Parser, parse_macro_input, punctuated::Punctuated, spanned::Spanned, visit_mut::VisitMut,
};

/// Turn a trait into a service. See the `architect` crate docs.
#[proc_macro_attribute]
pub fn service(attr: TokenStream, item: TokenStream) -> TokenStream {
    let local = match parse_options(attr.into()) {
        Ok(local) => local,
        Err(e) => return e.to_compile_error().into(),
    };
    let input = parse_macro_input!(item as ItemTrait);
    expand(input, local).unwrap_or_else(|e| e.to_compile_error()).into()
}

/// The only option: `local`.
fn parse_options(attr: TokenStream2) -> syn::Result<bool> {
    let idents = Punctuated::<Ident, syn::Token![,]>::parse_terminated.parse2(attr)?;
    let mut local = false;
    for ident in idents {
        if ident == "local" {
            local = true;
        } else {
            return Err(syn::Error::new(ident.span(), "unknown option; the only option is `local`"));
        }
    }
    Ok(local)
}

struct Method {
    name: Ident,
    is_async: bool,
    /// The argument names used in generated bodies: `__a0`, `__a1`, …
    args: Vec<Ident>,
    /// The signature with arguments renamed, `async` kept.
    sig: Signature,
    output: Type,
}

fn expand(mut tr: ItemTrait, local: bool) -> syn::Result<TokenStream2> {
    if !tr.generics.params.is_empty() || tr.generics.where_clause.is_some() {
        return Err(syn::Error::new(tr.generics.span(), "a service trait can't be generic"));
    }

    let mut methods = Vec::new();
    for item in &tr.items {
        let TraitItem::Fn(f) = item else {
            return Err(syn::Error::new(item.span(), "a service trait holds only methods (no associated types or constants)"));
        };
        if f.default.is_some() {
            return Err(syn::Error::new(f.span(), "service methods can't have default bodies; put shared logic in a free function"));
        }
        methods.push(method(&f.sig)?);
    }

    let vis = &tr.vis;
    let name = &tr.ident;
    let dyn_name = format_ident!("Dyn{}", name);
    let ref_name = format_ident!("{}Ref", name);
    let send = if local { quote!() } else { quote!(+ ::core::marker::Send) };
    let send_sync = if local { quote!() } else { quote!(: ::core::marker::Send + ::core::marker::Sync) };
    let sync = if local { quote!() } else { quote!(+ ::core::marker::Sync) };
    let box_future = if local { quote!(::architect::LocalBoxFuture) } else { quote!(::architect::BoxFuture) };
    let p = quote!(::architect::__private);

    // ── the native trait: `async fn` becomes `fn -> impl Future + Send` ──
    for item in &mut tr.items {
        let TraitItem::Fn(f) = item else { unreachable!() };
        if f.sig.asyncness.take().is_some() {
            let output = output_type(&f.sig.output);
            f.sig.output = syn::parse_quote!(-> impl ::core::future::Future<Output = #output> #send);
        }
    }

    // ── signatures ──
    let native_sig = |m: &Method| {
        let mut sig = m.sig.clone();
        if sig.asyncness.take().is_some() {
            let output = &m.output;
            sig.output = syn::parse_quote!(-> impl ::core::future::Future<Output = #output> #send);
        }
        sig
    };
    let dyn_sig = |m: &Method| {
        let mut sig = m.sig.clone();
        sig.ident = dyn_ident(&m.name);
        if sig.asyncness.take().is_some() {
            let lt = Lifetime::new("'__service", Span::call_site());
            sig.generics.params.insert(0, syn::parse_quote!(#lt));
            if let Some(FnArg::Receiver(r)) = sig.inputs.first_mut() {
                r.reference = Some((Default::default(), Some(lt.clone())));
                *r.ty = syn::parse_quote!(&#lt Self);
            }
            let mut elided = FillElided(lt.clone());
            for arg in sig.inputs.iter_mut().skip(1) {
                if let FnArg::Typed(t) = arg {
                    elided.visit_type_mut(&mut t.ty);
                }
            }
            let output = &m.output;
            sig.output = syn::parse_quote!(-> #box_future<#lt, #output>);
        }
        sig
    };

    let dyn_methods = methods.iter().map(|m| {
        let sig = dyn_sig(m);
        quote!(#[doc(hidden)] #sig;)
    });

    // Every `T: Trait` is a `DynTrait`.
    let blanket = methods.iter().map(|m| {
        let sig = dyn_sig(m);
        let (n, args) = (&m.name, &m.args);
        let call = quote!(<Self as #name>::#n(self, #(#args),*));
        let body = if m.is_async { quote!(#p::Box::pin(#call)) } else { call };
        quote!(#sig { #body })
    });

    // `dyn DynTrait` is a `Trait`.
    let from_dyn = methods.iter().map(|m| {
        let sig = native_sig(m);
        let (n, args) = (dyn_ident(&m.name), &m.args);
        let call = quote!(<Self as #dyn_name>::#n(self, #(#args),*));
        // The twin ties every borrow to one lifetime; an async block captures
        // each borrow separately, which the native signature requires. It
        // wraps the boxed future in place (no extra allocation).
        let body = if m.is_async { quote!(async move { #call.await }) } else { call };
        quote!(#sig { #body })
    });

    // `Arc<T>`, `Box<T>` and `&T` are a `Trait` when `T` is.
    let forward = |target: TokenStream2| {
        let methods = methods.iter().map(|m| {
            let sig = native_sig(m);
            let (n, args) = (&m.name, &m.args);
            quote!(#sig { <T as #name>::#n(&**self, #(#args),*) })
        });
        quote! {
            impl<T: #name + ?::core::marker::Sized> #name for #target {
                #(#methods)*
            }
        }
    };
    let for_arc = forward(quote!(#p::Arc<T>));
    let for_box = forward(quote!(#p::Box<T>));
    let for_ref = forward(quote!(&T));

    let dyn_doc = format!("The `dyn`-compatible twin of [`{name}`], implemented for every `{name}`. Async methods return a boxed future; sync methods are plain vtable calls.");
    let ref_doc = format!("The handle to hold a [`{name}`] by: `Arc<dyn {dyn_name}>`. It implements `{name}` itself.");

    Ok(quote! {
        #tr

        #[doc = #dyn_doc]
        #vis trait #dyn_name #send_sync {
            #(#dyn_methods)*
        }

        impl<T: #name #send #sync> #dyn_name for T {
            #(#blanket)*
        }

        impl #name for dyn #dyn_name {
            #(#from_dyn)*
        }

        #for_arc
        #for_box
        #for_ref

        #[doc = #ref_doc]
        #vis type #ref_name = #p::Arc<dyn #dyn_name>;
    })
}

fn method(sig: &Signature) -> syn::Result<Method> {
    if !sig.generics.params.is_empty() || sig.generics.where_clause.is_some() {
        return Err(syn::Error::new(sig.generics.span(), "service methods can't be generic: a generic method can't be called through `dyn`"));
    }
    match sig.inputs.first() {
        Some(FnArg::Receiver(r)) if r.reference.is_some() && r.mutability.is_none() => {}
        _ => return Err(syn::Error::new(sig.span(), "service methods take `&self`")),
    }
    if sig.variadic.is_some() || sig.constness.is_some() || sig.unsafety.is_some() || sig.abi.is_some() {
        return Err(syn::Error::new(sig.span(), "service methods are plain `fn` or `async fn`"));
    }
    let mut sig = sig.clone();
    let mut args = Vec::new();
    for (i, arg) in sig.inputs.iter_mut().skip(1).enumerate() {
        let FnArg::Typed(t) = arg else { unreachable!() };
        let ident = format_ident!("__a{}", i);
        if !matches!(*t.pat, Pat::Ident(_) | Pat::Wild(_)) {
            return Err(syn::Error::new(t.pat.span(), "service method arguments are plain names"));
        }
        *t.pat = syn::parse_quote!(#ident);
        args.push(ident);
    }
    Ok(Method { name: sig.ident.clone(), is_async: sig.asyncness.is_some(), args, output: output_type(&sig.output), sig })
}

/// The twin's name for a method: hidden, so it never clashes with the native one.
fn dyn_ident(name: &Ident) -> Ident {
    format_ident!("__dyn_{}", name)
}

fn output_type(output: &ReturnType) -> Type {
    match output {
        ReturnType::Default => syn::parse_quote!(()),
        ReturnType::Type(_, ty) => (**ty).clone(),
    }
}

/// Give every elided or `'_` lifetime in an argument type the future's
/// lifetime, so the boxed future may borrow from the arguments.
struct FillElided(Lifetime);

impl VisitMut for FillElided {
    fn visit_type_reference_mut(&mut self, r: &mut TypeReference) {
        if r.lifetime.is_none() {
            r.lifetime = Some(self.0.clone());
        }
        syn::visit_mut::visit_type_reference_mut(self, r);
    }

    fn visit_lifetime_mut(&mut self, lt: &mut Lifetime) {
        if lt.ident == "_" {
            *lt = self.0.clone();
        }
    }
}
