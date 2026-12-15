// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use syn::Expr;
use syn::visit_mut::VisitMut;

use super::super::*;

use crate::CompileType;
use crate::compiler::CodegenVisitor;
use crate::compiler::codegen::ir::SpecialWidget;
use crate::compiler::common::widget_kind::{check_support_widget, is_ui_widget};

impl CodeBuilder {
    #[cfg_attr(feature = "trace", tracing::instrument(skip_all, fields(span = ?span)))]
    pub fn node_widget_block(
        &mut self,
        span: Span,
        struct_name: String,
        final_tokens: &mut TokenStream,
        statement: &FireworkStatement,
        visitor: &mut CodegenVisitor,
    ) -> bool {
        if let FireworkAction::WidgetBlock(description) = &statement.action {
            let is_inside_closure = statement.parent_widget_id.is_some();
            let is_component = matches!(visitor.flags.compile_type, CompileType::Component);
            let is_inside_layout = description.in_layout;

            // Не кэшируется так как здесь профилирование показывает что расходы HashMap
            // выше чем экономия, без кэширование 780 микросекунд, с нмм ~970
            let instance_ident_upper = format_ident!("{}_INSTANCE", struct_name.to_uppercase());
            let field_ident = format_ident!("_fwc_widget_object_{}", description.id);

            let mut skin_path = self.cache.cache_skin_path(&description.skin);

            // Если это декларация компонента (функциональный виджет component!), то
            // необходимо записать в skin_path название структуры из поля target
            let is_component_declaration = if description.widget_type == "component" {
                let mut raw_component_path = String::new();
                for (name, field) in &description.fields {
                    if name == "target" {
                        raw_component_path = field.string.clone();
                    }
                }

                skin_path = self.cache.cache_skin_path(&raw_component_path);
                true
            } else {
                false
            };

            // При навигации нужно сгенерировать конструкцию виджета на основе скина
            let is_component_widget = description.widget_type == "component";
            let mut widget_init = match description.widget_type.as_str() {
                "component" => quote_spanned! { span=> #skin_path::new() },
                _ => quote_spanned! { span=>
                    #skin_path::new(1).expect("Failed to create widget instance")
                },
            };

            let mut widget_reactive = quote! {};

            // Выражение ключа, ключ нужен в динамических списках для оптимизиации
            // обхода в микрорантайме
            let mut key_expr: Option<TokenStream> = None;
            let mut widget_has_event = false;

            // Спеицальный ивент виджета вне общего порядка (как on_timeout)
            let mut special_event = quote! {};

            // Обход всех полей
            for (name, field) in &description.fields {
                // Поле в формате TokenStream для сохранения спанов при ошибках
                let field_value = &field.token_stream;

                if name == "key" {
                    key_expr = Some(field.token_stream.clone());
                    continue;
                }

                // Target у функционального виджета компонента это функциональное поле
                // которое не нужно в аргументах
                if is_component_declaration && name == "target" {
                    continue;
                }

                // Если это таймер, то target не учитывается
                if description.widget_type == "timer" && name == "target" {
                    continue;
                }

                if description.widget_type == "timer" && name == "on_timeout" && field.is_fn {
                    let mut closure_expr: Expr = match syn::parse2(field_value.clone()) {
                        Ok(expr) => expr,
                        Err(_) => {
                            continue;
                        }
                    };

                    visitor.visit_expr_mut(&mut closure_expr);

                    special_event = quote_spanned! (span => {
                        let mut _fwc_cl = #closure_expr;
                        _fwc_cl();
                    });

                    continue;
                }

                // Поле с именем skin нужно пропустить, так как оно явлется задающим
                if need_skip_props(name) {
                    continue;
                }

                if field.is_fn && is_event(name) {
                    widget_has_event = true;

                    // issue #4
                    {
                        let mut closure_expr: Expr = match syn::parse2(field_value.clone()) {
                            Ok(expr) => expr,
                            Err(_) => {
                                // Парсинг не может быть провален так как в случае синтаксической
                                // ошибки выполнение не дошло бы сюда
                                continue;
                            }
                        };

                        // Трнасформация замыкания
                        visitor.visit_expr_mut(&mut closure_expr);

                        let event_call = match name.as_str() {
                            "on_click" => quote_spanned! (span => {
                                if  _fwrt_hit_object_id == _fwc_wb_1.__id()
                                    && firework_ui::tiny_matches!(
                                        _fwrt_phase,
                                        firework_ui::AdapterClickPhase::Ended
                                ) {
                                    let mut _fwc_cl = #closure_expr;
                                    _fwc_cl();
                                }
                            }),

                            "on_touch" => quote_spanned! (span => {
                                if _fwrt_hit_object_id == _fwc_wb_1.__id() {
                                    let _fwc_answer_event = firework_ui::TouchEvent {
                                        x: _fwrt_x,
                                        y: _fwrt_y,
                                        phase: _fwrt_phase,
                                    };

                                    let mut _fwc_cl = #closure_expr;
                                    _fwc_cl(_fwc_answer_event);
                                }
                            }),

                            &_ => quote! {},
                        };

                        // Альтернативный ивент, не связанный с кликом
                        let alt_event_call = match name.as_str() {
                            "on_slide" => quote_spanned! (span => {
                                if let firework_ui::CurrentEvent::Slide {
                                    slider_id: _fwrt_slider_id,
                                    value: _fwrt_slide_value,
                                } = firework_ui::take_current_event() {
                                    if _fwrt_slider_id == _fwc_wb_1.__id() {
                                        let mut _fwc_cl = #closure_expr;
                                        _fwc_cl(_fwrt_slide_value);
                                    }
                                }
                            }),

                            "on_group_click" => quote_spanned! (span => {
                                if let firework_ui::CurrentEvent::GroupClick {
                                    group_id: _fwrt_group_id,
                                    index: _fwrt_group_index,
                                } = firework_ui::take_current_event() {
                                    if _fwrt_group_id == _fwc_wb_1.__id() {
                                        let mut _fwc_cl = #closure_expr;
                                        _fwc_cl(_fwrt_group_index);
                                    }
                                }
                            }),

                            &_ => quote! {},
                        };

                        widget_reactive.extend(quote_spanned! (span => {
                            if firework_ui::tiny_matches!(_fwc_event, firework_ui::LifeCycle::Event) {
                                if let firework_ui::CurrentEvent::Touch {
                                    hit_object_id: Some(_fwrt_hit_object_id),
                                    phase: _fwrt_phase,
                                    x: _fwrt_x,
                                    y: _fwrt_y,
                                } = firework_ui::take_current_event() {
                                    #event_call
                                }

                                #alt_event_call
                            }
                        }));

                        continue;
                    }
                }

                // Если это виджет который имеет визуальное отображение, то при клике на него
                // нужно вызывать __on_click из трейта Widget. Метод используется (в момент
                // написания комментария) для материальных виджетов чтобы придать им логику
                // (например, ripple для mbutton) и не создавать компоненты
                if is_ui_widget(&description.widget_type) {
                    let support = check_support_widget(&description.widget_type);

                    if support.on_click {
                        widget_reactive.extend(quote_spanned! (span => {
                            if firework_ui::tiny_matches!(_fwc_event, firework_ui::LifeCycle::Event) {
                                if let firework_ui::CurrentEvent::Touch {
                                    hit_object_id: Some(_fwrt_hit_object_id),
                                    phase: _fwrt_phase,
                                    x: _fwrt_x,
                                    y: _fwrt_y,
                                } = firework_ui::take_current_event() {
                                    if firework_ui::tiny_matches!(_fwrt_phase, firework_ui::AdapterClickPhase::Began) && _fwrt_hit_object_id == _fwc_wb_1.__id() {
                                        firework_ui::std_widgets::widget::Widget::__on_click(
                                            &_fwc_wb_1,
                                            (_fwrt_x, _fwrt_y),
                                        );
                                    }
                                }
                            }
                        }));
                    }

                    if support.on_touch {
                        widget_reactive.extend(quote_spanned! (span => {
                            if firework_ui::tiny_matches!(_fwc_event, firework_ui::LifeCycle::Event) {
                                if let firework_ui::CurrentEvent::Touch {
                                    hit_object_id: Some(_fwrt_hit_object_id),
                                    phase: _fwrt_phase,
                                    x: _fwrt_x,
                                    y: _fwrt_y,
                                } = firework_ui::take_current_event() {
                                    if _fwrt_hit_object_id == _fwc_wb_1.__id() {
                                        firework_ui::std_widgets::widget::Widget::__on_touch(
                                            _fwc_wb_1,
                                            (_fwrt_x, _fwrt_y),
                                            _fwrt_phase,
                                        );
                                    }
                                }
                            }
                        }));
                    }
                }

                // Название метода берётся из названия поля
                let method_ident = format_ident!("{}", name);

                // Генерируется установка значения по билдер паттерну. Через точку
                // вызывается метод, имя метода должено соотвестовать названию
                // поля. Внутрь метода пробрасывается само значение
                //
                // rect! {
                //  position: (10, 10),
                // }
                //
                // Превращается в
                // // Структура скина и айди лайаута в аргументах
                // [SKIN]::new(1).unwrap()
                //  .position((10, 10)) // Имя поля становится вызовом метода
                //                       // а вторая часть выражения становится
                //                       // аргументов этого метода
                if let Some(static_prop) = field.static_prop {
                    widget_init.extend(quote! { .#method_ident(#field_value, #static_prop) });
                } else {
                    widget_init.extend(quote! { .#method_ident(#field_value) });
                };

                if !field.sparks.is_empty() {
                    let mut condition = Vec::new();

                    // Генерация условия на то, что хотя-бы одна зависимость в снапшотах
                    // битовых масках изменилась
                    for (_, id) in field.sparks.iter() {
                        condition.push(check_flag_tokens(
                            &get_mask_name(*id),
                            normalize_bit_index(*id),
                        ));
                    }

                    // Пометить _fwc_z_dirty чтобы пересчитать z координаты виджетов можно
                    // только при изменении поля с именем z или если это component. Поле
                    // z само меняет z координату, из-за чего нужно подогнать все виджеты
                    // экрана или компонента, а также если это изменение поля декларации
                    // компонента, то нужно также пересчитать z, так как мы не знаем, что
                    // находится в компоненте и есть ли там что-то, меняющее z порядок
                    // - TODO: Теоритечски можно сделать более быстрее и получать от
                    // компонента его z dirty флаг, это нужно посмотреть как альтернативу
                    let mark_z_dirty = if name == "z" || is_component_widget {
                        quote! { _fwc_z_dirty = true; }
                    } else {
                        quote! {}
                    };

                    let method_name = if is_component_widget {
                        format_ident!("__fwc_set_{}", method_ident)
                    } else {
                        method_ident
                    };

                    let mark_layout_dirty = if is_inside_layout {
                        quote! { _fwc_wb_1.mark_dirty(); }
                    } else {
                        quote! {}
                    };

                    // Если это статическое поле динамического виджета, то вторым аргументом
                    // нужно передать его индекс
                    let setter = if let Some(static_prop) = field.static_prop {
                        quote! { _fwc_wb_1.#method_name(#field_value, #static_prop); }
                    } else {
                        quote! { _fwc_wb_1.#method_name(#field_value); }
                    };

                    widget_reactive.extend(quote! {
                        if #( #condition )||* {
                            #setter
                            #mark_layout_dirty
                            #mark_z_dirty
                        }
                    });
                }
            }

            // Для таймера нужно добавить отдельную конфигурацию, чтобы внести в него id таймера
            // как магическое число и _fwc_depth
            if description.widget_type == "timer"
                && let SpecialWidget::Timer(timer) = &description.special
            {
                let id = timer.id;

                // Для спарка таймера
                let mask_statement = if let Some(spark) = &timer.spark {
                    let mask = get_spark_mask(spark.1);
                    let mask_ident = format_ident!("_fwc_bitmask{}", mask);
                    let bit_id = normalize_bit_index(spark.1);
                    let name = format_ident!("{}", spark.0);

                    quote! {
                        if let Some(_val) = _fwc_wb_1.output_value.take() {
                            #name = _val;
                            #mask_ident.set(#mask_ident.get() | (1 << #bit_id));
                        }
                    }
                } else {
                    quote! {}
                };

                widget_init.extend(quote! {
                    .__fwc_timer_cfg(#id, _fwc_depth)
                });

                let timer_code = quote! {
                    let _fwc_wb_3 = _fwc_wb_1.id.get();
                    if id == _fwc_wb_3.0 && depth == _fwc_wb_3.1 {
                        #mask_statement
                        #special_event
                    }
                };

                #[cfg(feature = "safety")]
                let mut timer_slot_handling = quote! {
                    #instance_ident_upper.with(|inst| {
                        let mut _fwc_inst_guard = inst.borrow_mut();
                        let _fwc_inst = &mut *_fwc_inst_guard;

                        if let Some(ref mut _fwc_wb_1) = _fwc_inst.#field_ident.as_mut() {
                            #timer_code
                        }
                    });
                };

                #[cfg(not(feature = "safety"))]
                let mut timer_slot_handling = quote! {
                    unsafe {
                        let _fwc_inst = &mut *::core::ptr::addr_of_mut!(#instance_ident_upper);

                        if let Some(ref mut _fwc_wb_1) = _fwc_inst.#field_ident.as_mut() {
                            #timer_code
                        }
                    }
                };

                if !is_inside_closure {
                    timer_slot_handling = quote! {
                        #timer_code
                    };
                } else if is_component {
                    timer_slot_handling = quote! {
                        if let Some(ref mut _fwc_wb_1) = self.#field_ident {
                            #timer_code
                        }
                    };
                }

                let timeout_event_code = quote! {
                    if firework_ui::tiny_matches!(_fwc_event, firework_ui::LifeCycle::Event) {
                        if let firework_ui::CurrentEvent::Timeout {
                            timer_id: id, depth,
                        } = firework_ui::take_current_event() {
                            #timer_slot_handling
                        }
                    }
                };

                if is_inside_closure {
                    visitor.escape_tokens.push(timeout_event_code);

                    // Использование в замыкании означает, что каждое использование
                    // замыкания должно перезапускать таймер
                    widget_reactive.extend(quote! {
                        **_fwc_wb_1 = #widget_init;
                    });
                } else {
                    widget_reactive.extend(timeout_event_code);
                }
            }

            if is_component {
                widget_init.extend(quote! {
                    // ComponentData существует всегда, а без unwrap/expect нельзя сделать
                    // это в рамках Builder pattern
                    .__set_vcanvas(self._fwc__fwc_component.as_ref().expect("IE:14").substrate)
                });
            }

            let post_widget = if is_component_widget {
                // Здесь мы добавляем в widget_reactive создание _fwc_wb_2 чтобы обойти
                // бороу чекер, так как он не даст нам сделать это в post_widget, так как
                // до post_widget мы заимствуем _fwc_wb_1
                widget_reactive.extend(quote! { let _fwc_wb_2 = _fwc_wb_1.__is_dirty(); });

                quote! {
                    if _fwc_wb_2 {
                        let _fwc_context = firework_ui::BuildContext {
                            depth: _fwc_depth,
                            cycle: firework_ui::LifeCycle::Reactive,
                        };

                        _fwc_component_instance.flash(_fwc_context);
                    }

                    if firework_ui::tiny_matches!(_fwc_event, firework_ui::LifeCycle::Event) {
                        let _fwc_context = firework_ui::BuildContext {
                            depth: _fwc_depth,
                            cycle: _fwc_event,
                        };

                        _fwc_component_instance.__fwc_event(_fwc_context);
                    }
                }
            } else {
                quote! {}
            };

            if widget_has_event {
                // Если это компонент у которое есть event в декларации (верхняя
                // проверка на is_event), то происходит вызов __set_event метода
                // который есть только у компонентов и добавляет hit группу подложке
                // компонента
                if is_component_widget {
                    widget_init.extend(quote! {
                        .__set_event()
                    });
                }
            }

            let final_widget_init = if is_inside_layout {
                quote! { firework_ui::layout::LayoutState::new(#widget_init) }
            } else {
                widget_init
            };

            // Токен стрим для хранения обновления нужного бита в бит маске (активации
            // бита) чтобы показать что виджет жив
            let mut widget_update_bitmask = TokenStream::new();

            // Если отрисовка виджета является условной (он создан внутри условия
            // либо match) то он нужно в Some ветке делать его бит в битовой маске
            // активным. Битовая маска создаётся в самом начале функции и нулевая,
            // это означает что все условные виджеты будут невидмыми, после чего
            // во всех блоках декларации виджета будет установка нужного бита
            // в маске. Тем самым условные виджеты для которых не сработает условие
            // останутся нулями в битовой маске и будут скрыты. Тем самым условный
            // рендеринг будет работать для любых условий
            let condition_statement = if let Some(local_id) = description.is_maybe {
                let mask_id = get_spark_mask(local_id);
                let bit = normalize_bit_index(local_id);
                let mask_name = self.cache.cache_widget_bitmask(mask_id);

                widget_update_bitmask.extend(quote! {
                    #mask_name.set(#mask_name.get() | (1 << #bit));
                });

                quote! { (#mask_name.get() & (1 << #bit)) != 0 }
            } else {
                quote! { true }
            };

            #[cfg(not(feature = "safety"))]
            let _match_value = quote! {
                unsafe {
                    (*::core::ptr::addr_of_mut!(#instance_ident_upper)).#field_ident.as_mut()
                }
            };

            // Распределитель (distributor) это фильтр который фильтрует фазы циклы перед
            // передачей дочернему компоненту
            let distributor = if is_component_declaration {
                quote_spanned!(span=>
                    {
                        if matches!(
                            _fwc_event,
                            firework_ui::LifeCycle::Build | firework_ui::LifeCycle::Navigate
                        ) {
                            let _fwc_context = firework_ui::BuildContext {
                                depth: _fwc_depth,
                                cycle: _fwc_event,
                            };

                            _fwc_component_instance.flash(_fwc_context);
                        }
                    }
                )
            } else {
                quote::quote!()
            };

            let is_in_loop = description.has_microruntime;
            if is_in_loop {
                // У виджетов в циклах обязан быть ключ, это проверяется анализатором
                let key_token = key_expr.expect("Key field not found");

                let inner_tokens = quote_spanned!(span=>
                    // При любом изменении списка необходимо пересчитать z, так как это меняет
                    // z всех других элементов экрана или компонента
                    _fwc_z_dirty = true;

                    let mut _fwc_wb_1 = match _fwc_list_ref.entry(#key_token) {
                        firework_ui::ListEntry::Occupied(existing) => existing,
                        firework_ui::ListEntry::Vacant(vacant) => vacant.insert(#final_widget_init),
                    };

                    {
                        let _fwc_component_instance = &mut *_fwc_wb_1;
                        #distributor
                    }

                    #widget_reactive
                    #widget_update_bitmask

                    {
                        let _fwc_component_instance = &mut *_fwc_wb_1;
                        #post_widget
                    }
                );

                #[cfg(feature = "safety")]
                {
                    if is_component {
                        final_tokens.extend(quote_spanned!(span=>
                            {
                                let mut _fwc_list_ref = self.#field_ident.as_mut().unwrap();
                                #inner_tokens
                            }
                        ));
                    } else {
                        let tokens = quote! {
                            let mut _fwc_list_ref = _fwc_inst.#field_ident.as_mut().unwrap();
                            #inner_tokens
                        };

                        if is_inside_closure {
                            final_tokens.extend(quote_spanned!(span=>
                                #tokens
                            ));
                        } else {
                            final_tokens.extend(quote_spanned!(span=>
                                #instance_ident_upper.with(|inst| {
                                    let mut _fwc_inst_guard = inst.borrow_mut();
                                    let _fwc_inst = &mut *_fwc_inst_guard;
                                    #tokens
                                });
                            ));
                        }
                    }
                }

                #[cfg(not(feature = "safety"))]
                {
                    if is_component {
                        final_tokens.extend(quote_spanned!(span=>
                            {
                                let mut _fwc_list_ref = self.#field_ident.as_mut().unwrap();
                                #inner_tokens
                            }
                        ));
                    } else {
                        final_tokens.extend(quote_spanned!(span=>
                            {
                                let mut _fwc_list_ref = unsafe {
                                    (*::core::ptr::addr_of_mut!(#instance_ident_upper)).#field_ident.as_mut().unwrap()
                                };
                                #inner_tokens
                            }
                        ));
                    }
                }
            } else {
                #[cfg(feature = "safety")]
                {
                    let some_safe = quote_spanned!(span =>
                        Some(ref mut _fwc_wb_1) => {
                            {
                                let _fwc_component_instance: &mut _ = &mut *_fwc_wb_1;
                                #distributor
                            }

                            // widget_update_bitmask всегда должен стоять выше widget_reactive
                            // это нужно чтобы при изменении состояния в on_click или другом
                            // ивенте который обрабатывается в widget_reactive наборе токенов
                            // изменения в виджетных битмасках срабатывали. Дело в том, что
                            // в widget_update_bitmask битмаске в которой бит виджета и самому
                            // биту виджета всегда даётся 1. Но если в on_click написать строку
                            // с изменением состояния связанного с виджетом то в
                            // widget_reactive бит может стать 0. Благодаря такому порядку
                            // дефольная единица на бит виджета из widget_update_bitmask
                            // не будет вляить на ивенты из widget_reactive
                            #widget_update_bitmask
                            #widget_reactive

                            // Для случаев, когда ссылка нужна для флэша
                            {
                                let _fwc_component_instance: &mut _ = &mut *_fwc_wb_1;
                                #post_widget
                            }
                        },
                    );

                    if !is_component {
                        let tokens = quote! {
                            match _fwc_inst.#field_ident.as_mut() {
                                #some_safe
                                None => {
                                    _fwc_inst.#field_ident = Some(#final_widget_init);
                                    {
                                        let _fwc_component_instance = _fwc_inst.#field_ident.as_mut().unwrap();
                                        #distributor
                                    }
                                    #widget_update_bitmask
                                },
                            };
                        };

                        if is_inside_closure {
                            final_tokens.extend(quote_spanned!(span=>
                                #tokens
                            ));
                        } else {
                            final_tokens.extend(quote_spanned!(span=>
                                #instance_ident_upper.with(|inst| {
                                    let mut _fwc_inst_guard = inst.borrow_mut();
                                    let _fwc_inst = &mut *_fwc_inst_guard;
                                    #tokens
                                });
                            ));
                        }
                    } else {
                        final_tokens.extend(quote_spanned!(span=>
                            match self.#field_ident.as_mut() {
                                #some_safe
                                None => {
                                    self.#field_ident = Some(#final_widget_init);
                                    {
                                        let _fwc_component_instance = self.#field_ident.as_mut().unwrap();
                                        #distributor
                                    }
                                    #widget_update_bitmask
                                },
                            };
                        ));
                    }
                }

                // Обычный режим
                #[cfg(not(feature = "safety"))]
                {
                    let some_unsafe = quote_spanned!(span =>
                        Some(ref mut _fwc_wb_1) => {
                            {
                                let _fwc_component_instance = &mut *_fwc_wb_1;
                                #distributor
                            }

                            #widget_update_bitmask
                            #widget_reactive

                            {
                                let _fwc_component_instance = &mut *_fwc_wb_1;
                                #post_widget
                            }
                        },
                    );

                    if !is_component {
                        final_tokens.extend(quote_spanned!(span=>
                            match #_match_value {
                                #some_unsafe

                                None => {
                                    unsafe {
                                        let slot =
                                            &mut (*::core::ptr::addr_of_mut!(#instance_ident_upper)).#field_ident;

                                        *slot = Some(#final_widget_init);

                                        {
                                            let _fwc_component_instance = slot.as_mut().unwrap_unchecked();
                                            #distributor
                                        }
                                    }

                                    #widget_update_bitmask
                                }
                            };
                        ));
                    } else {
                        final_tokens.extend(quote_spanned!(span=>
                            match self.#field_ident.as_mut() {
                                #some_unsafe

                                None => {
                                    self.#field_ident = Some(#final_widget_init);

                                    {
                                        let _fwc_component_instance = unsafe {
                                            self.#field_ident.as_mut().unwrap_unchecked()
                                        };
                                        #distributor
                                    }

                                    #widget_update_bitmask
                                }
                            };
                        ));
                    }
                }
            }

            // Финализация
            if description.is_maybe.is_some() {
                #[cfg(feature = "safety")]
                if !is_component {
                    self.tokens.push(quote_spanned!(span=>
                        #instance_ident_upper.with(|inst| {
                            let mut _fwc_inst_guard = inst.borrow_mut();
                            let _fwc_inst = &mut *_fwc_inst_guard;

                            match _fwc_inst.#field_ident.as_mut() {
                                Some(_fwc_wb_1) => {
                                    if #condition_statement {
                                        firework_ui::std_widgets::widget::Widget::visible(_fwc_wb_1, true);
                                    } else {
                                        firework_ui::std_widgets::widget::Widget::visible(_fwc_wb_1, false);
                                    }
                                },
                                None => {},
                            };
                        });
                    ));
                }

                #[cfg(feature = "safety")]
                if is_component {
                    self.tokens.push(quote_spanned!(span=>
                        match self.#field_ident.as_mut() {
                            Some(_fwc_wb_1) => {
                                if #condition_statement {
                                    firework_ui::std_widgets::widget::Widget::visible(_fwc_wb_1, true);
                                } else {
                                    firework_ui::std_widgets::widget::Widget::visible(_fwc_wb_1, false);
                                }
                            },
                            None => {},
                        };
                    ));
                }

                #[cfg(not(feature = "safety"))]
                if !is_component {
                    self.tokens.push(quote_spanned!(span=>
                        match #_match_value {
                            Some(_fwc_wb_1) => {
                                if #condition_statement {
                                    firework_ui::std_widgets::widget::Widget::visible(_fwc_wb_1, true);
                                } else {
                                    firework_ui::std_widgets::widget::Widget::visible(_fwc_wb_1, false);
                                }
                            },

                            None => {},
                        };
                    ));
                }

                #[cfg(not(feature = "safety"))]
                if is_component {
                    self.tokens.push(quote_spanned!(span=>
                        match self.#field_ident.as_mut() {
                            Some(_fwc_wb_1) => {
                                if #condition_statement {
                                    firework_ui::std_widgets::widget::Widget::visible(_fwc_wb_1, true);
                                } else {
                                    firework_ui::std_widgets::widget::Widget::visible(_fwc_wb_1, false);
                                }
                            },

                            None => {},
                        };
                    ));
                }
            }

            // Вставка сбежавших токенов
            if statement.parent_widget_id.is_none() && !visitor.escape_tokens.is_empty() {
                let escaped = std::mem::take(&mut visitor.escape_tokens);
                final_tokens.extend(quote! {
                    #(#escaped)*
                });
            }

            return true;
        };

        false
    }
}

/// Метод который определяет нужно ли скипнуть пропс (Этот пропс выполняет функцию инструкций
/// для кодогенератора)
fn need_skip_props(props: &str) -> bool {
    props == "skin" ||    // Для того чтобы изменить отображение виджета
    props == "key" // Для динамических списков
}

fn is_event(props: &str) -> bool {
    props == "on_click" || props == "on_touch" || props == "on_slide" || props == "on_group_click"
}
