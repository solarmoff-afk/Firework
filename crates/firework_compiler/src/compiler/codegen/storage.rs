// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

#![allow(dead_code)]

use proc_macro2::{Ident, Span, TokenStream};
use quote::{format_ident, quote, quote_spanned};

use crate::compiler::codegen::code_builder::CodeBuilder;
use crate::compiler::codegen::generator::static_gen;
use crate::{CompileFlags, CompileType};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessMode {
    Normal,
    InsideClosure,
    Reentrant,
}

#[derive(Debug, Clone, Copy)]
pub struct AccessTarget {
    pub screen_index: u128,
    pub compile_type: CompileType,
    pub hot_reload: bool,
    pub mode: AccessMode,
}

impl AccessTarget {
    pub fn new(screen_index: u128, flags: CompileFlags) -> Self {
        Self {
            screen_index,
            compile_type: flags.compile_type,
            hot_reload: flags.hot_reload,
            mode: AccessMode::Normal,
        }
    }

    pub fn with_mode(mut self, mode: AccessMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn is_component(&self) -> bool {
        matches!(self.compile_type, CompileType::Component)
    }

    pub fn struct_name(&self) -> String {
        format!("ApplicationUiBlockStruct{}", self.screen_index)
    }

    pub fn instance_ident(&self) -> Ident {
        format_ident!("APPLICATIONUIBLOCKSTRUCT{}_INSTANCE", self.screen_index)
    }
}

pub struct FieldStorage;

impl FieldStorage {
    fn with_instance_mut(target: AccessTarget, span: Span, body: TokenStream) -> TokenStream {
        let instance_ident = target.instance_ident();

        #[cfg(feature = "safety")]
        match target.mode {
            AccessMode::Normal => quote_spanned! {span=>
                #instance_ident.with(|inst| {
                    let mut _fwc_inst_guard = inst.borrow_mut();
                    let _fwc_inst = &mut *_fwc_inst_guard;
                    #body
                })
            },
            AccessMode::InsideClosure => body,
            AccessMode::Reentrant => quote_spanned! {span=>
                #instance_ident.with(|inst| {
                    let _fwc_inst = unsafe { &mut *inst.as_ptr() };
                    #body
                })
            },
        }

        #[cfg(not(feature = "safety"))]
        quote_spanned! {span=>
            unsafe {
                let _fwc_inst = &mut *::core::ptr::addr_of_mut!(#instance_ident);
                #body
            }
        }
    }

    pub fn declare_instance(target: AccessTarget, fields: &[(String, String)]) -> TokenStream {
        let struct_name = target.struct_name();
        let instance_name = struct_name.to_uppercase();
        let code = static_gen::static_declaration(&instance_name, &struct_name, fields);
        if code.is_empty() {
            TokenStream::new()
        } else {
            CodeBuilder::convert_string_to_syn(&code)
        }
    }

    pub fn init_instance_tokens(
        target: AccessTarget,
        fields: &[(String, String)],
    ) -> TokenStream {
        let struct_name = target.struct_name();
        let instance_name = struct_name.to_uppercase();
        static_gen::init_instance_tokens(&instance_name, &struct_name, fields)
    }

    pub fn set_field(
        target: AccessTarget,
        field: &Ident,
        value: &TokenStream,
        span: Span,
    ) -> TokenStream {
        if target.is_component() {
            return quote_spanned! {span=>
                self.#field = Some(#value);
            };
        }

        let code = static_gen::set_field(
            &target.struct_name(),
            &field.to_string(),
            &value.to_string(),
        );
        CodeBuilder::convert_string_to_syn(&code)
    }

    pub fn take_field(target: AccessTarget, field: &Ident, span: Span) -> TokenStream {
        if target.is_component() {
            return quote_spanned! {span=>
                self.#field.take().expect("State not init")
            };
        }

        let code = static_gen::take_field(&target.struct_name(), &field.to_string());
        CodeBuilder::convert_string_to_syn(&code)
    }

    pub fn get_field_ref(
        target: AccessTarget,
        field: &Ident,
        var: &Ident,
        is_mut: bool,
    ) -> TokenStream {
        let struct_name = target.struct_name();
        let field_str = field.to_string();
        let var_str = var.to_string();

        let code = if is_mut {
            static_gen::get_field_ref_mut(&struct_name, &field_str, &var_str)
        } else {
            static_gen::get_field_ref(&struct_name, &field_str, &var_str)
        };

        CodeBuilder::convert_string_to_syn(&code)
    }

    pub fn copy_cell_field(
        target: AccessTarget,
        field: &Ident,
        cell: &Ident,
        span: Span,
    ) -> TokenStream {
        if target.is_component() {
            return quote_spanned! {span=>
                if let Some(val) = self.#field {
                    #cell.set(val);
                }
            };
        }

        let code = static_gen::copy_cell_field(
            &target.struct_name(),
            &field.to_string(),
            &cell.to_string(),
        );
        CodeBuilder::convert_string_to_syn(&code)
    }

    pub fn with_field_mut(
        target: AccessTarget,
        field: &Ident,
        var: &Ident,
        on_some: &TokenStream,
        on_none: Option<&TokenStream>,
        span: Span,
    ) -> TokenStream {
        let else_branch = on_none.map(|b| quote_spanned!(span=> else { #b }));

        if target.is_component() {
            return quote_spanned! {span=>
                if let Some(ref mut #var) = self.#field {
                    #on_some
                } #else_branch
            };
        }

        let body = quote_spanned! {span=>
            if let Some(ref mut #var) = _fwc_inst.#field {
                #on_some
            } #else_branch
        };

        Self::with_instance_mut(target, span, body)
    }

    pub fn with_field_or_init(
        target: AccessTarget,
        field: &Ident,
        var: &Ident,
        init_expr: &TokenStream,
        on_some: &TokenStream,
        on_none: &TokenStream,
        span: Span,
    ) -> TokenStream {
        if target.is_component() {
            return quote_spanned! {span=>
                match self.#field.as_mut() {
                    Some(ref mut #var) => { #on_some }
                    None => {
                        self.#field = Some(#init_expr);
                        let #var = self.#field.as_mut().unwrap();
                        #on_none
                    }
                }
            };
        }

        let body = quote_spanned! {span=>
            match _fwc_inst.#field.as_mut() {
                Some(ref mut #var) => { #on_some }
                None => {
                    _fwc_inst.#field = Some(#init_expr);
                    let #var = _fwc_inst.#field.as_mut().unwrap();
                    #on_none
                }
            }
        };

        Self::with_instance_mut(target, span, body)
    }

    pub fn with_field_move(
        target: AccessTarget,
        field: &Ident,
        var: &Ident,
        on_some: &TokenStream,
        span: Span,
    ) -> TokenStream {
        if target.is_component() {
            return quote_spanned! {span=>
                if let Some(#var) = self.#field {
                    #on_some
                }
            };
        }

        let body = quote_spanned! {span=>
            if let Some(#var) = _fwc_inst.#field.take() {
                #on_some
            }
        };

        Self::with_instance_mut(target, span, body)
    }
}
