// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

pub use super::super::*;

use crate::compiler::analyze::expr::props::PropsFinder;

impl Analyzer {
    /// Метод обёртка над SparkFinder чтобы быстро найти наличие спарка в выражении
    /// используется в коде чтобы проверить явлется ли блок реактивным и получить вектор
    /// спарков который содержит кортеж (имя, айди)
    /// - mut (в &mut self) нужен из-за таблицы айди пропсов, кдуа необходимо записывать
    ///   актуальный айди, если записи для этого пропса ещё нет
    pub fn get_sparks(&mut self, expr: &Expr) -> ExprAnalyzeResult {
        let mut found = Vec::new();

        let mut finder = SparkFinderWithId {
            scope: &self.lifetime_manager.scope,
            found: &mut found,
        };

        finder.visit_expr(expr);

        let mut result = ExprAnalyzeResult::new();
        result.sparks = found;

        if let Some(component_name) = &self.context.now_component.0
            && let Some(component) = self.context.ir.component_structs.get_mut(component_name)
        {
            let mut props = Vec::new();
            for prop in &component.props {
                props.push(prop.raw());
            }

            let mut found = Vec::new();

            let mut finder = PropsFinder {
                props: &props,
                found: &mut found,
            };
            finder.visit_expr(expr);

            // Теперь нужно заполнить айдишники через таблицу
            let mut new_found = Vec::new();
            for spark in &found {
                let id = if let Some(prop_id) = component.component_prop_id.get(&spark.0) {
                    prop_id
                } else {
                    self.context.spark_counter += 1;
                    component
                        .component_prop_id
                        .insert(spark.0.clone(), self.context.spark_counter);

                    &self.context.spark_counter
                };

                new_found.push((spark.0.clone(), *id));
            }

            result.sparks.extend(new_found.clone());
            result.props.extend(new_found);
        }

        result
    }

    /// Проверяет строку на то, что она является дженерик-пропом. То есть одна заглавная
    /// латинская буква. Например, T, U, A и так далее
    pub fn is_generic(&self, string: &str) -> bool {
        string.len() == 1 && string.as_bytes()[0].is_ascii_uppercase()
    }

    pub fn is_name_permitted_prop(&self, string: &str) -> bool {
        string != "target"
            && string != "position"
            && string != "size"
            && string != "visible"
            && string != "z"
            && string != "set_z"
            && string != "layout"
            && string != "get_z_size"
            && string != "unmount"
            && string != "set_vcanvas"
            && string != "width"
            && string != "height"
    }
}

/// Результат анализа выражения
#[derive(Debug, Clone)]
pub(crate) struct ExprAnalyzeResult {
    pub sparks: Vec<(String, usize)>,
    pub props: Vec<(String, usize)>,
}

impl ExprAnalyzeResult {
    pub fn new() -> Self {
        Self {
            sparks: Vec::new(),
            props: Vec::new(),
        }
    }

    #[allow(dead_code)]
    pub fn len(&self) -> usize {
        self.sparks.len()
    }

    /// Удаляет спарк по имени и айди
    pub fn delete_spark(&mut self, spark: (&String, usize)) {
        self.sparks.retain(|(s, _)| s != spark.0);
    }

    pub fn append(&mut self, expr: &mut ExprAnalyzeResult) {
        self.sparks.append(&mut expr.sparks);
    }

    pub fn is_empty(&self) -> bool {
        self.sparks.is_empty()
    }

    pub fn dedup(&mut self) {
        self.sparks.dedup();
    }

    pub fn extend(&mut self, other: &ExprAnalyzeResult) {
        self.sparks.extend(other.sparks.iter().cloned());
    }
}
