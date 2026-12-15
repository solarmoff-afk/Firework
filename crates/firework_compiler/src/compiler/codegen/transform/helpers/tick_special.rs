// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use quote::quote;

use super::super::*;

use crate::compiler::codegen::ir::SpecialWidget;
use crate::compiler::codegen::ir::WidgetDescription;

impl CodegenVisitor<'_> {
    pub fn gen_tick_resolver(&self, description: &WidgetDescription) -> TokenStream {
        let mut resolver = quote! {};

        match &description.special {
            SpecialWidget::Timer(_timer) => {
                resolver = quote! {
                    if _fwc_wb_2 {
                        let _fwc_wb_3 = _fwc_element.id.get();

                        firework_ui::dispatch_event(firework_ui::CurrentEvent::Timeout {
                            timer_id: _fwc_wb_3.0,
                            depth: _fwc_wb_3.1,
                        });
                    }
                };
            }

            SpecialWidget::Slider => {
                resolver = quote! {
                    if _fwc_wb_2 {
                        firework_ui::dispatch_event(firework_ui::CurrentEvent::Slide {
                            slider_id: _fwc_element.__id(),
                            value: _fwc_element.current_value(),
                        });
                    }
                };
            }

            SpecialWidget::Group => {
                resolver = quote! {
                    if _fwc_wb_2 {
                        firework_ui::dispatch_event(firework_ui::CurrentEvent::GroupClick {
                            group_id: _fwc_element.__id(),
                            index: _fwc_element.last_clicked_index(),
                        });
                    }
                };
            }

            SpecialWidget::None => {}
        }

        resolver
    }
}
