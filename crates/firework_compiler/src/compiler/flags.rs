// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

#[derive(Debug, Clone, Copy)]
pub enum CompileType {
    Screen,
    Shared,
    Component,
}

#[derive(Debug, Clone, Copy)]
pub struct CompileFlags {
    pub compile_type: CompileType,
    pub hot_reload: bool,

    // Только для экрана, это аргумент макроса атрибута #[ui] который нужен, чтобы указать адрнс
    // роутинга этого экрана. К слову, тут тот ещё хак, чтобы не убирать copy у структуры
    #[allow(dead_code)]
    pub route: Option<&'static str>,

    pub master: bool,
}

impl CompileFlags {
    pub fn new() -> Self {
        Self {
            compile_type: CompileType::Screen,
            hot_reload: false,
            route: None,
            master: false,
        }
    }
}
