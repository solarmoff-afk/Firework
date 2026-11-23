// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use super::super::*;

use crate::CompileType;

impl CodeBuilder {
    /// Инициализация реактивной переменной. Сюда вписывается первое значение которое
    /// будет у спарка при инициализаци. Оно будет установлено в статику при первом
    /// запуске экрана (контекст Build) и дальше будет происходить аренда на стэк
    /// через .take из статики. Инициализировать спарк можно через let mut a = spark!(0)
    /// (или другое значение, часто может быть нужен тип данных) либо через
    ///
    /// ```ignore
    /// let mut my_spark: u32 = spark!({
    ///     println!("Код");
    ///     10
    /// });
    /// ```
    ///
    /// Тип во второй записи нужно указывать всегда. Код внутри будет выполнен только
    /// один раз за жизнь экрана (Только при контексте Build), тип данных нужно указывать
    /// так как значение поднимается в статику и является полем структуры после компиляции,
    /// но анализатор иногда может угадать тип если он очевиден. Спарки без mut менять нельзя
    /// что позволяет создать данные которые защищены от изменения, но при этом которые
    /// не пересчитываются каждый раз
    #[cfg_attr(feature = "trace", tracing::instrument(skip_all, fields(span = ?span)))]
    pub fn node_initial_spark(
        &self,
        span: Span,
        struct_name: String,
        final_tokens: &mut TokenStream,
        statement: &FireworkStatement,
    ) -> bool {
        if let FireworkAction::InitialSpark {
            id,
            expr_body,
            expr_body_tokens,
            name,
            is_mut,
            ..
        } = &statement.action
        {
            let field_name = format!("_fwc_spark_{}", id);
            let struct_name_upper = struct_name.to_uppercase();

            // Если спарк инициализирован как мутабельный то нужно создать мутабельную
            // переменную для аренды из статики. Если спарк был инициализирован без mut
            // то переменная создаётся также без mut чтобы не было предупреждения.
            // Ключевая хитрость в том что вместо
            //  let mut a = spark!(0);
            // Создаётся примерно
            //  let mut a = {instance_name}.spark0.take();
            // Владение полностью у пользователя, никаких обёрток, ссылок и уиных
            // указателей
            let mut modifier = TokenStream::new();
            if *is_mut {
                modifier = quote!(mut);
            }

            let ident = format_ident!("{}", name);

            let target = self.target(statement.screen_index);

            let value_tokens = if target.is_component() {
                expr_body_tokens.clone()
            } else {
                Self::convert_string_to_syn(&expr_body.to_string())
            };

            let set_expr = FieldStorage::set_field(target, &field_ident, &value_tokens, span);
            let take_expr = FieldStorage::take_field(target, &field_ident, span);

            final_tokens.extend(quote_spanned!(span=>
                if firework_ui::tiny_matches!(
                    _fwc_event,
                    firework_ui::LifeCycle::Build
                ) {
                    #set_expr
                }

                let #modifier #ident = #take_expr;
            ));

            return true;
        };

        false
    }
}
