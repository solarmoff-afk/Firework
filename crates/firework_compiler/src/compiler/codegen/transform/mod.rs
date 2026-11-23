// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

pub mod helpers;
pub mod traits;
mod visitors_mut;

use proc_macro2::TokenStream;
use quote::format_ident;
use std::collections::HashMap;
use syn::spanned::Spanned;
use syn::visit_mut::VisitMut;
use syn::*;

#[cfg(feature = "trace")]
use tracing::instrument;

use super::code_builder::CodeBuilder;
use super::generator::bitmask_gen::*;
use super::generator::static_gen::*;
use super::ir::{FireworkIR, FireworkStatement};

use crate::CompileFlags;
use crate::compiler::codegen::storage::AccessTarget;

pub struct CodegenVisitor<'a> {
    pub escape_tokens: Vec<TokenStream>,

    // IR от анализатора, содержит плоские семантические метки для каждого стейтемента,
    // а также содержит снапшот (Мапинг спан -> метка стейтемента)
    pub ir: &'a mut FireworkIR,

    // При каждом входе в функцию проверяется есть ли запись о ней в ir, если есть то
    // этот флаг поднимается, если нет то отпускается. Если он поднят то нужно генерировать
    // код для UI, если нет то это обычная функция. Содержит внутри айди экрана который
    // используется в структуре и экземпляре которые создаются
    pub ui_id: Option<u128>,

    pub builder: CodeBuilder,

    pub mask_count: HashMap<u128, u8>,
    pub widget_mask_count: HashMap<u128, u8>,

    // Поле публичное, так как оно нужно в CocdeBuilder для генерации специального кода
    // обращения для компонентов
    pub flags: CompileFlags,

    functions_count: u16,

    // Нвходясь в компоненте мы берём соотвествующее имя аргумента контекста из данных
    // анализатора чтобы использовать для вытаскивания фазы цикла
    last_context_arg_name: Option<String>,
}

impl<'a> CodegenVisitor<'a> {
    pub fn new(ir: &'a mut FireworkIR) -> Self {
        Self {
            escape_tokens: Vec::new(),
            builder: CodeBuilder::new(CompileFlags::new()),
            ir,
            ui_id: None,
            mask_count: HashMap::new(),
            widget_mask_count: HashMap::new(),
            flags: CompileFlags::new(),
            functions_count: 0,
            last_context_arg_name: None,
        }
    }

    pub fn set_flags(&mut self, flags: CompileFlags) {
        self.flags = flags;
        self.builder.flags = flags;
    }

    #[cfg_attr(feature = "trace", tracing::instrument(skip_all))]
    pub fn generate_code(
        &mut self,
        stmt: &Stmt,
        statements: &[FireworkStatement],
        body: TokenStream,
    ) -> TokenStream {
        self.find_mask_counts();
        self.find_widget_mask_counts();

        // Чтобы обойти borrow checker (так как билдеру нужен self чтобы дёрнуть методы
        // визитора) используется снятие владения из структуры что освобождает self и
        // позволяет использовать его для передачи. Может показаться что этот код
        // приведёт к неправильному поведению в рекурсивеом анализе
        //
        // | Корень (захватывает и отпускает)
        // |- Виджет (захватывает и...
        // |--- Замыкание (Вызывает visit_expr_mut из визитора)
        // |--- (Отпускает только здесь)
        //
        // Но на деле это не создаёт проблем так как CodeBuilder не хранит данные которые
        // нужны для кодогенерации (например ir), а только получает их из-за чего это
        // работает
        let mut builder = std::mem::take(&mut self.builder);
        let output = builder.build(stmt, statements, body, self);
        self.builder = builder;

        output
    }

    /// Проходится по всем экранам и вычисляет сколько нужно битовых масок для отслеживания
    /// реактивеости, по 64 спарка на одну битовую маску
    pub(crate) fn find_mask_counts(&mut self) {
        for (_screen_name, _screen_signature, screen_id) in self.ir.screens.iter() {
            // Вычисление количества битовых масок, одна битовая маска это 64 бита
            let spark_count = match self.ir.screen_data.get(screen_id) {
                Some(data) => data.spark_count,
                None => 0,
            };

            // Расчёт сколько нужно битовых масок на основе количество спарков
            // 1 -> 1, 19 -> 1, 64 -> 1, 67 -> 2, 98 -> 2, 128 -> 2, 136 -> 3
            self.mask_count
                .insert(*screen_id, get_spark_mask(spark_count));
        }
    }

    pub(crate) fn find_widget_mask_counts(&mut self) {
        for (_screen_name, _screen_signature, screen_id) in self.ir.screens.iter() {
            // Вычисление количества битовых масок
            let widget_count = match self.ir.screen_data.get(screen_id) {
                Some(data) => data.maybe_widgets.count,
                None => 0,
            };

            let mut count = get_spark_mask(widget_count);
            if widget_count == 0 {
                count = 0;
            }

            self.widget_mask_count.insert(*screen_id, count);
        }
    }

    pub(crate) fn target(&self, screen_index: u128) -> AccessTarget {
        AccessTarget::new(screen_index, self.flags)
    }
}

impl<'a> VisitMut for CodegenVisitor<'a> {
    fn visit_file_mut(&mut self, i: &mut File) {
        self.analyze_file_mut(i);
    }

    fn visit_block_mut(&mut self, i: &mut Block) {
        self.analyze_block_mut(i);
    }

    fn visit_item_mut(&mut self, i: &mut Item) {
        self.analyze_item_mut(i);
    }
}
