// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

#![allow(dead_code)]

pub mod actions;
pub mod format;
pub mod reactive_block;
pub mod shared;
pub mod snapshot;
pub mod widget;

use proc_macro2::Span;
use std::collections::HashMap;
use syn::Generics;

pub use actions::FireworkAction;
pub use reactive_block::FireworkReactiveBlock;
pub use shared::FireworkSharedState;
pub use shared::SharedData;
pub use snapshot::{Snapshot, SpanKey};
pub use widget::{FireworkWidgetField, SpecialWidget, TimerWidget, WidgetDescription};

/// Раст команда (statement) записанная анализатором
#[derive(Debug, Clone)]
pub struct FireworkStatement {
    // Семантическая метка которая кратко говорит что делает эта строка, создаёт спарк,
    // обновляет спарк, дропает спарк и так далее
    pub action: FireworkAction,

    // Явлется ли это реактивным блоком
    pub is_reactive_block: bool,

    // Текущий индекс (Может быть полезен для дебага, работает через счётчик)
    pub index: usize,

    // Имя экрана к которому относится стейтемент
    pub screen_name: String,

    // Строковое представления собранное из токенов, нужно для инлайна
    pub string: String,

    // К какому виджету принадлежит, это нужно для содержимого замыканий в виджетах чтобы
    // определить какой именно блок кода дёргать зная айди виджета
    pub parent_widget_id: Option<usize>,

    pub reactive_loop: bool,

    pub depth: u16,
    pub screen_index: u128,

    pub span: Span,

    // Входит ли этот стейтемент в helper! {}
    pub in_helper: bool,
}

#[derive(Debug, Clone)]
pub struct FireworkIR {
    // Айди элемента в векторе это номер statement
    pub statements: Vec<FireworkStatement>,

    // Карта Спан -> Виртуальный стейтемент
    pub snapshot: Snapshot,

    // Последний спан который был задан. Используется чтобы разместить
    pub last_span: Option<SpanKey>,

    // Соотвествие экрана (название функции) и структуры экрана в формате вектора
    // кортежей (Имя поля, тип) для структуры
    pub screen_structs: HashMap<String, ScreenDeclaration>,

    // Соотвествие компонента (название структуры) и дополнительных полей которые собрал
    // анализатор
    pub component_structs: HashMap<String, ComponentDeclaration>,

    pub screens: Vec<(
        String,
        String,
        u128, // Id экрана
    )>,

    // Хэшмап для хранения id экрана -> информация которую собрал анализатор
    pub screen_data: HashMap<u128, ScreenData>,
    pub shared: SharedData,

    // Находимся ли мы в helper! {} инструменте разработчика. Не в AnalyzeContext так как
    // эти данные нужны при push, чтобы изменить в Statement
    pub in_helper: bool,

    span: Span,

    // Мастеры этого экрана, которые пользователь объявил через master! {target: ...}
    // вызов мастеров генерируется в самом начале (В background слое) и в самом конце
    // (в foreground слое) и передаёт всю информацию экрана
    pub masters: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ComponentProp {
    pub name: String,
    pub _type: String,
    pub id: usize,

    // Бит в битовой маске пропсов компонента
    pub bit: usize,
}

impl ComponentProp {
    pub fn raw(&self) -> (String, String, usize) {
        (self.name.clone(), self._type.clone(), self.id)
    }
}

#[derive(Debug, Clone, Default)]
pub struct ComponentDeclaration {
    pub fields: Vec<(String, String)>,
    pub context_arg_name: String,
    pub widgets: WidgetsStorage,

    // Карта для дженериков компонентов
    pub tcomponents: Generics,
    pub struct_generics: Generics,

    pub props: Vec<ComponentProp>,
    pub props_counter: usize,

    // Таблица которая хранит бит пропа для битовой маски. При использовании пропа как спарк
    // мы пытаеся взять айди из этой таблицы, если его нет для пропа, то берётся счётчик
    // спарков и сюда добавляется значение в формате
    //  - PropName: spark_count
    pub component_prop_id: HashMap<String, usize>,

    pub events: ComponentEvents,
}

impl ComponentDeclaration {
    pub fn find_prop(&self, name: String) -> Option<ComponentProp> {
        for prop in &self.props {
            if prop.name == name {
                return Some(prop.clone());
            }
        }

        None
    }
}

#[derive(Debug, Clone, Default)]
pub struct ComponentEvents {
    pub on_click: bool,
    pub on_touch: bool,
    pub on_timeout: bool,
    pub on_slide: bool,
    pub on_group_click: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ScreenDeclaration {
    pub fields: Vec<(String, String)>,
    pub widgets: WidgetsStorage,
}

#[derive(Debug, Clone, Default)]
pub struct WidgetsStorage {
    pub widgets: Vec<(
        /* Имя поля (0) */ String,
        /* Тип виджета (1) */ ScreenWidgetType,
        /* В цикле ли он (2) */ bool,
        /* Есть ли забитый z (3) */ bool,
        /* Дескриптор виджета (4) */ WidgetDescription,
    )>,
}

#[derive(Debug, Clone)]
pub enum ScreenWidgetType {
    Base,      // Обычный виджет
    Component, // Компонент
}

#[derive(Debug, Clone, Default)]
pub struct ScreenData {
    pub spark_count: usize,
    pub maybe_widgets: MaybeWidgets,
    pub dynamic_widgets: Vec<usize>,
}

impl ScreenData {
    pub fn new() -> Self {
        Self {
            spark_count: 0,
            maybe_widgets: MaybeWidgets::new(),
            dynamic_widgets: Vec::new(),
        }
    }
}

/// Структура для хранения состяния условных виджетов
#[derive(Debug, Clone, Default)]
pub struct MaybeWidgets {
    // Сколько всего условных виджетов
    pub count: usize,

    // Карта айди спарка -> айди условных виджетов которые создаются в блоке который зависит
    // от этого спарка
    pub spark_widget_map: HashMap<usize, Vec<usize>>,
}

impl MaybeWidgets {
    pub fn new() -> Self {
        Self {
            count: 0,
            spark_widget_map: HashMap::new(),
        }
    }
}

impl FireworkIR {
    pub fn new() -> Self {
        Self {
            statements: Vec::new(),
            snapshot: Snapshot::new(),
            last_span: None,
            screen_structs: HashMap::new(),
            component_structs: HashMap::new(),
            screens: Vec::new(),
            screen_data: HashMap::new(),
            shared: SharedData::new(),
            span: Span::call_site(),
            in_helper: false,
            masters: Vec::new(),
        }
    }

    /// Добавляет виртуальный стейтемент в IR, использует текущий спан который устанавливается
    /// через метод set_span как ключ в снапшоте чтобы записать туда виртуальный стейтемент
    pub fn push(&mut self, mut stmt: FireworkStatement) {
        stmt.in_helper = self.in_helper;
        self.push_from_key(stmt.clone(), SpanKey::from_span(stmt.span));
    }

    /// Этот метод вставляет стейтемент в начало ячейки снапшота под текущим спаном. Не
    /// работает для плоского дебаг списка, только для снапшота
    pub fn push_front(&mut self, mut stmt: FireworkStatement) {
        stmt.in_helper = self.in_helper;
        self.push_front_from_key(stmt.clone(), SpanKey::from_span(stmt.span));
    }

    pub fn push_from_key(&mut self, mut stmt: FireworkStatement, span_key: SpanKey) {
        stmt.in_helper = self.in_helper;
        self.last_span = Some(span_key.clone());

        // Теперь просто вставляем, без Vec
        self.snapshot
            .statements
            .entry(span_key.clone())
            .or_default()
            .push(stmt.clone());

        self.statements.push(stmt);

        if !self.snapshot.order.contains(&span_key) {
            self.snapshot.order.push(span_key);
        }
    }

    pub fn push_front_from_key(&mut self, mut stmt: FireworkStatement, span_key: SpanKey) {
        stmt.in_helper = self.in_helper;
        self.last_span = Some(span_key.clone());

        self.snapshot
            .statements
            .entry(span_key.clone())
            .or_default()
            .insert(0, stmt.clone());

        // В дебаг список вообще не используется вставка
        self.statements.push(stmt);

        if !self.snapshot.order.contains(&span_key) {
            self.snapshot.order.push(span_key);
        }
    }

    /// Устанавливает спан по которому будут добавлены виртуальные стейтементы через
    /// push после этого вызова
    pub fn set_span(&mut self, span: Span) {
        self.last_span = Some(SpanKey::from_span(span));
        self.span = span;
    }

    /// Получение текущего спан ключа (Спан ключ это строка которая получена из Span)
    pub fn get_current_span(&self) -> Option<&SpanKey> {
        self.last_span.as_ref()
    }

    /// Возвращает последний оригинальный спан
    pub fn get_span(&self) -> Span {
        self.span
    }

    pub fn get_current_statements(&self) -> Option<&Vec<FireworkStatement>> {
        if let Some(span_key) = &self.last_span {
            self.snapshot.statements.get(span_key)
        } else {
            None
        }
    }

    pub fn get_current_statements_count(&self) -> Option<usize> {
        if let Some(span_key) = &self.last_span {
            Some(self.snapshot.statements.get(span_key)?.len())
        } else {
            None
        }
    }

    pub fn get_current_statements_mut(&mut self) -> Option<&mut Vec<FireworkStatement>> {
        if let Some(span_key) = &self.last_span {
            self.snapshot.statements.get_mut(span_key)
        } else {
            None
        }
    }

    pub fn get_statements_by_span(&self, span: Span) -> Option<&Vec<FireworkStatement>> {
        let key = SpanKey::from_span(span);
        self.snapshot.statements.get(&key)
    }

    pub fn get_statement_by_spankey(
        &mut self,
        key: SpanKey,
        index: usize,
    ) -> Option<&mut FireworkStatement> {
        self.snapshot.statements.get_mut(&key)?.get_mut(index)
    }

    pub fn get_statements_by_span_mut(
        &mut self,
        span: Span,
    ) -> Option<&mut Vec<FireworkStatement>> {
        let key = SpanKey::from_span(span);
        self.snapshot.statements.get_mut(&key)
    }
}
