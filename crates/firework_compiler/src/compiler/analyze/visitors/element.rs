// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use quote::format_ident;
use syn::spanned::Spanned;

pub use super::super::*;

use crate::compiler::codegen::ir::TimerWidget;
use crate::compiler::codegen::ir::{ScreenWidgetType, SpecialWidget, WidgetDescription};
use crate::compiler::common::widget_kind::{check_widget_info, is_functional_widget, is_ui_widget};

impl<'ast> Analyzer {
    /// Макрос который используются не в выражении, а как отдельный statement (команда)
    pub(crate) fn analyze_macro(&mut self, i: &'ast Macro) {
        let name = i.path.to_token_stream().to_string();

        let widget_span = i.path.span();
        self.context.statement.span = widget_span;

        if self.validate_element(i, &name) {
            return;
        }

        // Лайаут это конструкция layout_name! { // Обычный раст код }; все токены
        // внутри нужно распарсить как обычный раст код через block (Не file и не expr)
        // установка настроек лайаута идёт через специальный функциональный виджет
        // layout!(...); сам лайаут это лишь контейнер для виджетов. Такой подход
        // позволяет оставить DSL только на уровне виджетов, а весь остальной код
        // держать как чистый раст
        if is_layout(&name) {
            self.handle_layout(i);
        } else if name == "master" {
            // Мастер это специальный экран который подключатеся к другим экранам. Его суть в
            // том, что его можно использовать на множестве экранов, добавляя туда FAB, app_bar
            // и друние виджеты и компоненты на задний и передний фон
            self.handle_master(i);
        } else if is_widget(&name) {
            // Виджет это строительный блок ui, имеет синтаксис widget_name!(field: 123);
            // в отличии от лайаута там не валидный rust код, а специальный DSL который
            // похож на конструкцию структур. Пример:
            //
            // rect! {
            //  image: "test.png".to_string(),
            // }
            let args: WidgetArgs = match syn::parse2(i.tokens.clone()) {
                Ok(args) => args,
                Err(_e) => {
                    // Ошибка FE007, нарушение синтаксиса DSL виджета. Синтаксис только
                    //
                    // widget_name! {
                    //   field1: 10,
                    //   field2: 20,
                    //   field3, // Сахар если есть переменная field3
                    // }
                    self.context
                        .errors
                        .push(compile_error_spanned(i.tokens.clone(), WIDGET_PARSE_ERROR));

                    // Выход чтобы не продолжать
                    return;
                }
            };

            let mut fields_map: Vec<(String, FireworkWidgetField)> = Vec::new();

            let mut key_type = "u64".to_string();
            let mut has_key = false;
            let mut has_z = false;
            let mut has_skin: Option<String> = None;

            // Поле target у таймера
            let mut timer_target = false;
            let mut timer_target_expr = None;

            // Поле output у таймера
            let mut timer_output = false;

            // Событие on_timeout у таймера
            let mut timer_on_timeout = false;

            // Сюда добавляются все дженерик пропы, чтобы потом вставить их в структуру экрана или
            // компонента
            let mut generics: Vec<Ident> = Vec::new();

            // Динамические виджеты это виджеты, которые имеют N количество элементов которые
            // задаются в коде экрана/компонента где виджет используется. У таких виджетов есть
            // статические пропы и динамические. Статические пропы захардкожены в коде и
            // компилятор может их посчитать, статически выделив массив. Динамический прос же
            // сразу передаёт вектор, что делает виджет сразу же действительно динамическим,
            // но при этом такой код не скомпилируется в no_alloc. Статические пропсы нельзя
            // использовать при активном динамическом
            let widget_info = check_widget_info(&name);

            // Количество статических пропсов, которое позже можно использовать чтобы задать
            // количество статических элементов через константу в дженерике
            let mut static_props_count = 0;

            // Есть ли динамически проп
            let mut dynamic_prop = false;

            for prop in &args.properties {
                let prop_name = prop.name.to_string();

                match prop_name.as_str() {
                    "key" => has_key = true,
                    "skin" => has_skin = Some(prop.value.to_token_stream().to_string()),
                    "z" => has_z = true,

                    "on_click" => {
                        if let Some(component_name) = &self.context.now_component.0
                            && let Some(component) =
                                self.context.ir.component_structs.get_mut(component_name)
                        {
                            component.events.on_click = true;
                        }
                    }

                    "on_touch" => {
                        if let Some(component_name) = &self.context.now_component.0
                            && let Some(component) =
                                self.context.ir.component_structs.get_mut(component_name)
                        {
                            component.events.on_touch = true;
                        }
                    }

                    // Для таймера
                    "target" => {
                        timer_target = true;
                        timer_target_expr = Some(prop.value.clone());
                    }

                    "output" => timer_output = true,
                    "on_timeout" => timer_on_timeout = true,

                    "on_slide" => {
                        if let Some(component_name) = &self.context.now_component.0
                            && let Some(component) =
                                self.context.ir.component_structs.get_mut(component_name)
                        {
                            component.events.on_slide = true;
                        }
                    }

                    "on_group_click" => {
                        if let Some(component_name) = &self.context.now_component.0
                            && let Some(component) =
                                self.context.ir.component_structs.get_mut(component_name)
                        {
                            component.events.on_group_click = true;
                        }
                    }

                    _ => {}
                }

                // Локальная переменная для того, чтобы не добавлять индекс если это не статик
                // проп, но в элементе есть статичные пропсы
                let mut is_static_prop = false;

                if let Some(ref info) = widget_info {
                    if prop_name.as_str() == info.static_prop.as_str() {
                        static_props_count += 1;
                        is_static_prop = true;
                    }

                    if prop_name.as_str() == info.dynamic_prop.as_str() {
                        dynamic_prop = true;
                    }
                }

                // Если этот про не статичный (то есть он не указан как статичный в информации
                // виджета), то в структуру пропа добавляется None, а если он статичен, то
                // в структуру добавляется Some(индекс). Это нужно чтобы при кодогенерации
                // вызывать не просто метод пропа, а ещё и вторым аргументом передавать
                // индекс, чтобы он вставлял нужный элемент в массив по этому индексу
                let static_prop = if static_props_count == 0 || !is_static_prop {
                    None
                } else {
                    Some(static_props_count)
                };

                let field_string = prop.value.to_token_stream().to_string();
                let mut this_field = FireworkWidgetField {
                    sparks: Vec::new(),
                    string: field_string.clone(),
                    token_stream: prop.value.to_token_stream(),

                    // Изначально это не замыкание
                    is_fn: false,
                    static_prop,
                };

                let analyze_result = self.get_sparks(&prop.value);
                this_field.sparks.extend(analyze_result.sparks);

                if let Expr::Closure(closure) = &prop.value {
                    let saved_parent = self.context.statement.parent_widget_id;

                    self.context.statement.parent_widget_id = Some(self.context.widget_counter);
                    self.visit_expr(&closure.body);
                    self.context.statement.parent_widget_id = saved_parent;

                    // Если выражение это Closure то поле является замыканием
                    this_field.is_fn = true;
                }

                let is_generic = self.is_generic(&prop_name);
                if !is_generic {
                    fields_map.push((prop_name, this_field));
                } else {
                    generics.push(format_ident!("{}", field_string));
                }

                if let Some(attr) = prop.get_attribute("key_type")
                    && let Some(args) = &attr.args
                    && let Some(first) = args.first()
                {
                    key_type = first.to_string();
                }
            }

            // В динамических виджетах запрещено использовать и статические и динамически пропы
            // вместе, это вызывает ошибку FE038
            if dynamic_prop && static_props_count > 0 {
                self.context.errors.push(compile_error_spanned(
                    i.tokens.clone(),
                    WIDGET_STATIC_DYNAMIC_MIX_ERROR,
                ));
                return;
            }

            // Если в инициализации виджета есть поле skin то это должна быть структура с
            // методом build
            let mut _skin_struct: Option<String> = None;

            if let Some(skin) = has_skin {
                _skin_struct = Some(skin.clone());
            } else {
                // Иначе нужно использовать метод чтобы получить стандартную структуру
                // для скина этого виджета
                _skin_struct = map_skin(&name);
            }

            // Микрорантайм это контейнер который может хранится на куче (Vec или Smallvec)
            // и нужен в динамических списках чтобы разместить хэндлы рендер движка для
            // примитивных объектов созданных из виджетов внутри цикла
            let mut has_microruntime = false;

            // У функциональных виджетов нет скина, а если поле _skin_struct пустое
            // то значит это функиональный виджет
            let mut skin_field = _skin_struct.clone().unwrap_or("".to_string());

            // Для того, чтобы добавить виджет в IR к экрану, нужны параметры для создания
            // структуры WidgetStorage
            let mut widget_type = ScreenWidgetType::Base;

            // Для специальных виджетов
            let mut special = SpecialWidget::None;
            if name == "timer" {
                if let Some(component_name) = &self.context.now_component.0
                    && let Some(component) =
                        self.context.ir.component_structs.get_mut(component_name)
                {
                    component.events.on_timeout = true;
                }

                // Если мы в замыкании и есть on_timeout ивент, то нужно выкинуть ошибку
                if self.lifetime_manager.in_closure.is_some() && timer_on_timeout {
                    self.context.errors.push(compile_error_spanned(
                        i.tokens.clone(),
                        TIMER_ON_TIMEOUT_IN_CLOSURE_ERROR,
                    ));
                    return;
                }

                // Если у таймера есть target, но нет output, либо наоборот, есть output, но
                // нет target. Ошибки FE034 и FE035
                if timer_target && !timer_output {
                    self.context.errors.push(compile_error_spanned(
                        i.tokens.clone(),
                        TIMER_TARGET_WITHOUT_OUTPUT_ERROR,
                    ));
                    return;
                } else if timer_output && !timer_target {
                    self.context.errors.push(compile_error_spanned(
                        i.tokens.clone(),
                        TIMER_OUTPUT_WITHOUT_TARGET_ERROR,
                    ));
                    return;
                }

                // Эта переменная нужна, чтобы заполнить её при наличии спарка и использовать
                // в заполнении SpecialWidget
                let mut timer_spark: Option<(String, usize)> = None;

                skin_field = if let Some(ident) = timer_target_expr
                    && let Some(simple) = simple_ident(&ident)
                    && let Some(spark) = self.lifetime_manager.find_spark_type(&simple)
                {
                    timer_spark = Some((simple, spark.1));
                    format!("{}<{}>", skin_field, /* Тип */ spark.0)
                } else {
                    self.context.errors.push(compile_error_spanned(
                        i.tokens.clone(),
                        TIMER_TARGET_SIMPLE_NAME_ERROR,
                    ));

                    format!("{}<()>", skin_field)
                };

                special = SpecialWidget::Timer(TimerWidget {
                    write: timer_target && timer_output,
                    event: timer_on_timeout,
                    id: self.context.timer_counter,
                    spark: timer_spark,
                });
                self.context.timer_counter += 1;
            }

            // Слайдеры
            if name == "mslider" {
                special = SpecialWidget::Slider;
            }

            if name == "msegment" {
                special = SpecialWidget::Group;
            }

            // Если это вставка компонента в экран или другой компонент мы должны найти target
            // (это структура компонента) и использовать его как поле для структуры экрана
            // или компонента куда мы вставим компонент
            if name == "component" {
                // Виджет нужно добавить в структуру как коипонент. Это нужно для расчёта z
                // иерархии деерва
                widget_type = ScreenWidgetType::Component;

                for prop in &args.properties {
                    if prop.name == "target" {
                        let expr = &prop.value;
                        skin_field = quote::quote!(#expr).to_string();
                    }
                }

                // Генерация дженерика для скина в случае декларации T-компонента
                if !generics.is_empty() {
                    let raw_skin_field = format_ident!("{}", skin_field);
                    let generic = quote::quote! {
                        #raw_skin_field<#(#generics),*>
                    };

                    skin_field = generic.to_string();
                }
            }

            if static_props_count > 0 {
                skin_field = format!("{}<{}>", skin_field, static_props_count);
            } else if dynamic_prop {
                // Динамическая версия скина
                skin_field = format!("{}Dynamic>", skin_field);
            }

            // Находимся ли мы внутри лайаута (проверка на то, есть ли хук на лайаут блок)
            let in_layout = !self.context.layout_hook.is_empty();

            // Виджеты внутри лайаут оборачиваются в LayoutState чтобы там кэшировать данные
            // лайаута
            let wrap_in_layout = is_ui_widget(&name) && in_layout;
            if wrap_in_layout {
                skin_field = format!("firework_ui::layout::LayoutState<{}>", skin_field);
            }

            // Если это цикл (for, while или loop) необходимо обработать его специально, ибо
            // все виджеты внутри являются частью динамических списков
            if self.is_loop {
                has_microruntime = true;
                self.context.microruntime_widgets.has_widgets = true;

                // Если есть атрибут capacity, то необходимо задать именно его как константу.
                // Капасити это сколько будет выделено списку, для alloc режима это
                // with_capacity для обоих векторов при инициализации, для no-alloc это
                // рахзмер массива
                skin_field = if let Some(capacity) = self.context.capacity {
                    format!(
                        "firework_ui::DynList<{}, {}, {}>",
                        key_type, skin_field, capacity
                    )
                } else {
                    format!("firework_ui::DynList<{}, {}>", key_type, skin_field)
                };

                self.context
                    .ir
                    .screen_data
                    .entry(self.context.statement.screen_index)
                    .or_default()
                    .dynamic_widgets
                    .push(self.context.widget_counter);

                if !has_key {
                    self.context.errors.push(compile_error_spanned(
                        i.tokens.clone(),
                        WIDGET_KEY_REQUIRED_ERROR,
                    ));
                }
            }

            self.context.statement.string = i.to_token_stream().to_string();

            let descriptor = WidgetDescription {
                // Тип виджета это то, что указывается в макросе при его декларации как имя
                // макросы. Например: rect!, text!, component!, layout! и так далее
                widget_type: name.clone(),

                // Поля это пропсы виджета, они находятся внутри макроса, например:
                // rect! { size: 100 }, size это проп виджета. Он будет в HashMap
                fields: fields_map,

                // Функциональный виджет означает, что он не имеет отображения на экране, а
                // является лишь функцией. Например: component! для вставки компонента и
                // layout! для настройки компоновки
                is_functional: is_functional_widget(&name),

                id: self.context.widget_counter,

                // Микрорантайм значит, что это не один вмджет, а динамический список, так как
                // виджет создан внутри цикла
                has_microruntime,

                // Скин означает то, какой тип данных будет создан в структуре экрана или
                // компонента. Например Button, но конкретно там будет Option<Button> из-за
                // природы кодогенерации
                skin: _skin_struct.unwrap_or("".to_string()),

                // is_maybe означает, является ли виджет условным, то есть находится ли он
                // в условии
                is_maybe: if self.context.is_maybe {
                    for spark in &self.context.spark_stack {
                        self.context
                            .spark_widget_map
                            .entry(spark.1)
                            .or_default()
                            .push(self.context.maybe_widgets_counter);
                    }

                    Some(self.context.maybe_widgets_counter)
                } else {
                    None
                },

                special,
                in_layout: wrap_in_layout,
            };

            if let Some(hook) = self.context.layout_hook.last() {
                // Мы сохранили стейтемент где находится основной лайаут (vertical! или
                // другой) чтобы в дескрипторе (тут, в функциональном виджете) мы могли
                // добавить его в LayoutBlock. Благодаря этому layout! {} может быть где
                // угодно
                let statement = self.get_statement_from_hook(hook.clone());

                if name == "layout" {
                    if let FireworkAction::LayoutBlock(_, _, desc, _, _) = &mut statement.action {
                        *desc = Some(descriptor);
                    }

                    visit::visit_macro(self, i);
                    return;
                } else {
                    // Если мы находимся внутри лайаута и это не конфигурационный виджет
                    // лайаута, то необходимо вставить этот виджет в поле детей лайаута
                    if let FireworkAction::LayoutBlock(_, _, _, _, children) = &mut statement.action
                    {
                        children.push(descriptor.clone());
                    }
                }
            }

            // Имя поля в структуре куда будет записан виджет через скин или компонент. Это
            // отдельная переменная чтобы использовать в добавлении и как поля структуры для
            // основной кодегенерации, как и как виджет в структуру для генерации расчёта
            // иерархии дерева по z координате
            let widget_field_name = format!("widget_object_{}", self.context.widget_counter);

            // Только если в skin_struct была добавлена структура нужно добавить поле
            // в структуру экрана. Если поля нет то это функциональный виджет который
            // не получил скин через поле skin. Это делается после обработки layout!
            // дескриптора так как для layout не нужно поле виджета со скином
            self.add_field_to_struct(widget_field_name.clone(), skin_field.to_string());

            // Отдельное добавление виджета для кодоегенрации расчёта z иерархии
            self.add_widget_to_struct(
                widget_field_name,
                widget_type,
                has_microruntime,
                has_z,
                descriptor.clone(),
            );

            let widget_block = FireworkAction::WidgetBlock(descriptor);
            self.context.statement.action = widget_block;

            // FIX: Замыкания в полях виджета создавали ситуацию когда виджет записывался
            // под спаном замыкания и для него не генерировался код, здесь же спан заранее
            // сохраняется и пуш происходит под него
            self.context.statement.span = widget_span;

            self.context.ir.push(self.context.statement.clone());
            self.statement_index += 1;

            if has_microruntime {
                self.context
                    .microruntime_widgets
                    .widgets
                    .push(self.context.widget_counter);
                self.context.microruntime_widgets.count += 1;
            }

            // Если внутри реактивного блока происходит декларация UI то стандартное условие
            // выполнить если фаза Build или navigate или состояние изменилось не работает,
            // так как при клике (Event) все три условия не выполняются. Это критично для
            // динамических списков так как они требуют чтобы кто-то их дёргал. Если внутри
            // реактивного блока есть декларация виджета (не важно обычного, условного или
            // динамического) то он и все родительские реактивные блоки в стэке помечаются
            // как часть декларации UI и в условии также будет выполнение при Event, а обычные
            // реактивные блоки без виджетов внутри не будут затронуты
            let stack = self.context.reactive_block_stack.clone();
            for reactive_hock in &stack {
                let statement = self.get_statement_from_hook(reactive_hock.clone());

                if let FireworkAction::ReactiveBlock(_, _, is_ui) = &mut statement.action {
                    *is_ui = true;
                }
            }

            self.context.widget_counter += 1;

            // Если вызов находится в условии или паттерн матчинге (Match) то виджет является
            // условным
            if self.context.is_maybe {
                self.context.maybe_widgets_counter += 1;
            }
        } else if name == "effect" {
            self.effect_marker(i);
        }

        visit::visit_macro(self, i);
    }

    fn handle_layout(&mut self, i: &'ast Macro) {
        let name = i.path.to_token_stream().to_string();
        let inner_tokens = &i.tokens;

        // Микрорантайм это специальный тип данных firework_ui::DynList
        let mut has_microruntime = false;
        if let Some((_start, need_microruntime)) = self.reactive_block {
            has_microruntime = need_microruntime;
        }

        let parse_result: syn::Result<Block> = syn::parse2(quote::quote! {
            {
                #inner_tokens
            }
        });

        if let Ok(block) = parse_result {
            // До входа в новый лайаут блок снимает флаг чтобы при конфигурации
            // нового лайаута не было FE009, делаем это до прохода по командам
            // внутри лайаут блока
            self.descript_layout = false;

            // Текущая глубина
            let old_layout_depth = self.context.layout_depth;
            self.context.layout_depth += 1;

            let current_depth = self.context.layout_depth;
            if let Some(parent_hook) = self.context.layout_hook.last() {
                let parent_statement = self.get_statement_from_hook(parent_hook.clone());
                if let FireworkAction::LayoutBlock(_, _, _, _, parent_children) =
                    &mut parent_statement.action
                {
                    parent_children.push(WidgetDescription {
                        widget_type: name.clone(),
                        fields: Vec::new(),
                        is_functional: true,
                        id: current_depth,
                        has_microruntime: false,
                        skin: String::new(),
                        is_maybe: None,
                        special: SpecialWidget::None,
                        in_layout: true,
                    });
                }
            }

            // Изначально дескриптор None, но ниже сохраняется хук на эту запись в IR чтобы
            // потом при нахождении дескриптора layour! {} записать внутренности в этот
            // лайаут блок
            self.context.statement.action = FireworkAction::LayoutBlock(
                name.clone(),
                has_microruntime,
                None,
                self.context.layout_depth,
                Vec::new(),
            );

            self.context.statement.screen_index = self.lifetime_manager.scope.screen_index;
            self.context.statement.depth = self.lifetime_manager.scope.depth;
            self.context.ir.push(self.context.statement.clone());

            if let Some(hook) = self.get_hook() {
                self.context.layout_hook.push(hook);
            }

            self.lifetime_manager.scope.depth += 1;
            self.context.statement.depth += 1;

            // Добавление перед парсингом вложенных команд
            self.context.layouts_count += 1;

            let old_in_halper = self.context.ir.in_helper;

            // Режим диагностики включается только если мы в макросе helper! {}
            if i.path.is_ident("helper") {
                self.context.ir.in_helper = true;
            }

            for statement in block.stmts {
                // Парсинг всех команд внутри
                self.visit_stmt(&statement);
            }

            self.context.layout_hook.pop();
            self.context.layout_depth = old_layout_depth;
            self.context.ir.in_helper = old_in_halper;

            self.context.layouts_count -= 1;
            self.lifetime_manager.scope.depth -= 1;
            self.context.statement.depth -= 1;
            self.context.statement.action = FireworkAction::DefaultCode;
            self.context.statement.string = "}".to_string();
            self.statement_index += 1;
            self.context.ir.push(self.context.statement.clone());
        } else {
            // FE008, невалидный синтаксис в лайауте. Как уже было сказанно ранее,
            // лайаут требует полностью валидный раст синтаксис
            self.context
                .errors
                .push(compile_error_spanned(i.tokens.clone(), LAYOUT_PARSE_ERROR));
        }
    }

    fn handle_master(&mut self, i: &'ast Macro) {
        let args: WidgetArgs = match syn::parse2(i.tokens.clone()) {
            Ok(args) => args,
            Err(_) => {
                self.context
                    .errors
                    .push(compile_error_spanned(i.tokens.clone(), WIDGET_PARSE_ERROR));
                return;
            }
        };

        let mut target: Option<String> = None;

        for prop in &args.properties {
            if prop.name == "target" {
                target = simple_path(&prop.value);
            }
        }

        match target {
            Some(some_target) => self.context.ir.masters.push(some_target),
            None => {
                self.context.errors.push(compile_error_spanned(
                    i.tokens.clone(),
                    MASTER_TARGET_REQUIRED_ERROR,
                ));
            }
        }
    }

    fn validate_element(&mut self, i: &'ast Macro, name: &str) -> bool {
        // Проверка что лайаут конфигурируется только один раз в лайаут блоке
        if name == "layout" {
            if self.descript_layout {
                // FE009
                self.context.errors.push(compile_error_spanned(
                    // Весь макрос
                    i,
                    LAYOUT_MULTIPLE_ERROR,
                ));

                // Если это функциональный виджет layout то нужно выйти
                return true;
            }

            self.descript_layout = true;
        }

        if (is_layout(name) || is_widget(name)) && !matches!(i.delimiter, MacroDelimiter::Brace(_))
        {
            self.context
                .errors
                .push(compile_error_spanned(i, MACRO_BRACE_ERROR));

            return true;
        }

        false
    }
}

pub fn simple_ident(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Path(path) => {
            if path.qself.is_none() && path.path.segments.len() == 1 {
                let seg = &path.path.segments[0];
                if seg.arguments.is_none() {
                    return Some(seg.ident.to_string());
                }
            }

            None
        }

        _ => None,
    }
}

pub fn simple_path(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Path(path)
            if path.qself.is_none() && path.path.segments.iter().all(|s| s.arguments.is_none()) =>
        {
            Some(
                path.path
                    .segments
                    .iter()
                    .map(|s| s.ident.to_string())
                    .collect::<Vec<_>>()
                    .join("::"),
            )
        }
        _ => None,
    }
}
