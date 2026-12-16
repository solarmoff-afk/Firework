// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use syn::Error;

/// Нельзя затенять спарк переменную, это нужно для упрощения составления IR и кодогенерации
/// на его основе. Продолжение этого правила: FE004
pub const SPARK_SHADOWING_ERROR: &str = "\
error[FE002]: spark variables cannot be shadowed
   = note: shadowing a variable that was initialized with spark!() breaks the reactive chain
   = help: use a different variable name instead of shadowing
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Спарк должен быть инициализирован с прямой аннотацией типа, но встроенный TypeChecker
/// может дать тип данных если он очевиден (Например, spark!(10)), но не если это клон
/// или другое неяное указание типа
pub const SPARK_TYPE_ERROR: &str = "\
error[FE003]: type annotations needed for spark variable
   = note: spark!() creates a reactive value that requires an explicit type
   = help: annotate the variable type: `let mut name: Type = spark!(value);`
   = help: example annotate the variable type: `let mut name: u32 = spark!(0);`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Продолжение FE002, при инициаилизации реактивной переменной нужно использовать
/// уникальное имя для этой области видимости
pub const SPARK_UNIQUE_NAME_ERROR: &str = "\
error[FE004]: spark variable requires a unique name
   = note: spark!() must be initialized with a new variable name
   = help: use a different name that is not already in scope
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Запрещено использовать несколько спарков в одном выражении, это нужно для упрощения
/// генерации IR
pub const SPARK_MULTIPLE_ERROR: &str = "\
error[FE006]: multiple spark!() calls in the same expression are not allowed
   = note: each expression can only contain one spark!() initializer
   = help: split the expression into separate spark variable declarations
   = help: example: `let mut a = spark!(1); let mut b = spark!(2); let c = a - b;`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Нарушение синтаксиса Widget DSL
pub const WIDGET_PARSE_ERROR: &str = "\
error[FE007]: failed to parse widget macro invocation
   = note: expected syntax: `widget_name! { field: value, field: value }`
   = help: check that all fields follow the `field: value` pattern
   = help: fields must be separated by commas
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Невалидный rust код в использовании лайаута
pub const LAYOUT_PARSE_ERROR: &str = "\
error[FE008]: failed to parse layout macro invocation
   = note: layout macros expect valid Rust code, custom syntax is only available in widgets
   = help: use valid Rust expressions inside the layout block
   = note: example: `vstackl! { println!(\"Hi!\"); };`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Запрещено использовать функциональный виджет layout! несколько раз, так как нельзя
/// на ходу измененить настройки лайаута без использвания состояния
pub const LAYOUT_MULTIPLE_ERROR: &str = "\
error[FE009]: layout!() widget can only be used once per layout block
   = note: layout configuration has already been set in this block
   = help: remove duplicate layout!() widget calls
   = help: keep only one layout!() widget at the beginning of the block
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Запрещено использовать () или [] в маркерах firework. Это нужно так как вызовы типа
/// rect!(margin: 123); будут неправильно обработаны syn и будут дубликаты в IR из-за
/// чего кодогенерация будет неверной
pub const MACRO_BRACE_ERROR: &str = "\
error[FE010]: widget and layout macros only accept `{}` braces
   = note: using `()` or `[]` is not supported
   = help: change to curly braces: `widget_name! { ... }` or `layout_name! { ... }`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Для изменения спарка (реактивной переменной) она должна быть мутабельной. Это правило
/// не имеет технического обоснования, нужно просто для единообразия с обычным растом
/// (чтобы нельзя было изменять имутабельную переменную если она реактивная)
pub const SPARK_MUT_REQUIRED_ERROR: &str = "\
error[FE011]: cannot assign to reactive variable without `mut`
   = note: `spark!()` creates a reactive value that may be mutated
   = help: consider changing this binding to `mut`: `let mut name: Type = spark!(value);`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Эффект должен содержать блок с логикой которая будет вызываться при изменении зависимостей
pub const EFFECT_MISSING_BODY_ERROR: &str = "\
error[FE012]: effect!() requires a body block as the last argument
   = note: effect!() tracks reactive dependencies and re-runs the body when they change
   = help: add a block `{ ... }` after the reactive variables
   = help: example: `effect!(spark1, spark2, { println!(\"changed!\"); });`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Запрещено инициализировать спарк в ветках match или if без использования блока
pub const SPARK_BLOCK_REQUIRED_ERROR: &str = "\
error[FE014]: spark!() cannot be initialized in a simple expression arm
   = note: reactive variables require an explicit block scope `{ ... }` for lifetime tracking
   = help: wrap the branch body in curly braces and use a let binding
   = help: example: `0 => { let mut a = spark!(0); }`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Spark_ref можно использовать только в контексте shared
pub const SPARK_REF_CONTEXT_ERROR: &str = "\
error[FE015]: spark_ref!() can only be used inside a shared! {} block
   = note: shared! blocks provide global state that can be accessed across multiple functions
   = note: for local references, use `&` on a regular spark!() variable instead
   = help: move this spark_ref!() call inside a shared! block
   = help: or replace with `&spark!()` for local reactive variables
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Синтаксис spark_ref только имя значения в сегменте state! {} внутри shared! {} блока
pub const SPARK_REF_SYNTAX_ERROR: &str = "\
error[FE016]: spark_ref!() expects a single state name, not an expression
   = note: syntax: `spark_ref!(state_name)`
   = note: the state name must be declared in a state! {} block inside the shared! block
   = help: remove any extra syntax like field access, method calls, or arithmetic
   = help: example: `spark_ref!(counter)` instead of `spark_ref!(counter + 1)`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Spark_ref нельзя использовать в сложных выражениях
pub const SPARK_REF_COMPLEX_ERROR: &str = "\
error[FE017]: spark_ref!() cannot be used in complex expressions
   = note: spark_ref!() is a single-purpose macro that only returns a reference
   = help: assign the result to a variable first, then use that variable
   = help: example:
         let mut ref = spark_ref!(counter);
         *ref = new_value;
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Такое глобальное состояние не найдено в state сегменте при попытке использовать в
/// вызове spark_ref
pub const SPARK_REF_NOT_FOUND_ERROR: &str = "\
error[FE018]: state name `{}` not found in state! segment
   = note: spark_ref!() can only reference names declared in a state! {} block
   = help: check that the state! {} block appears BEFORE the shared! block containing spark_ref!()
   = help: verify the spelling of the state name matches the declaration
   = note: state declaration example: `state! { counter: i32 = 0, }`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Виджеты в циклах должны иметь пропс key
pub const WIDGET_KEY_REQUIRED_ERROR: &str = "\
error[FE019]: widget inside a loop requires a `key` prop
   = note: widgets created in loops need unique keys to maintain reactive state across iterations
   = help: add a `key` prop to the widget: `widget_name! { key: value, field: value }`
   = note: key type defaults to `u64`, but can be customized with `#[key_type(Type)]` attribute
   = help: example: `widget_name! { #[key_type(u32)] key: index, }`
   = help: example with tuple: `widget_name! { #[key_type((i32, i32))] key: (row, col) }`
   = note: for more information, see: [WORK IN PROGRESS]
";

pub const COMPONENT_FLASH_UNSAFE_ERROR: &str = "\
error[FE020]: method `flash` cannot be marked as `unsafe`
   = note: Firework calls the `flash` method from the parent screen or component without an explicit unsafe block
   = help: remove `unsafe` from the method signature
   = help: if you need to perform unsafe operations, use an internal `unsafe { ... }` block
   = help: if you intended to create a custom method, avoid using reserved names: `flash`, `new`, or `__fwcf_*`
   = note: for more information, see: [WORK IN PROGRESS]
";

pub const COMPONENT_FLASH_RETURN_ERROR: &str = "\
error[FE021]: method `flash` must not have a return value
   = note: the `flash` method is a one-way lifecycle hook; its output is not captured
   = help: remove the return type from the signature
   = help: to pass data back to the parent, consider a functional prop with a mutable reference: `name: Prop<&mut T>`
   = note: remember that functional props (unlike structural ones) may be `None` during events or fine-grained updates
   = note: for more information, see: [WORK IN PROGRESS]
";

pub const COMPONENT_FLASH_MUT_SELF_ERROR: &str = "\
error[FE022]: method `flash` must take `&mut self`
   = note: components must be able to mutate their internal state and reactive variables (sparks)
   = note: Firework stores intermediate reactive data within the component structure itself
   = help: change the first argument to `&mut self`
   = note: for more information, see: [WORK IN PROGRESS]
";

pub const COMPONENT_FLASH_CONTEXT_MISSING_ERROR: &str = "\
error[FE023]: `BuildContext` is missing or misplaced in `flash` signature
   = note: the context is required to communicate with the parent and determine the current execution mode
   = note: `BuildContext` must be the second argument, immediately following `&mut self`
   = help: add `context: BuildContext` as the second argument: `fn flash(&mut self, context: BuildContext, ...)`
   = note: `BuildContext` implements `Copy` and should not be passed by reference
   = note: for more information, see: [WORK IN PROGRESS]
";

pub const COMPONENT_FLASH_INVALID_ARG_ERROR: &str = "\
error[FE024]: invalid argument type `{}` in `flash` method
   = note: only `Prop<T>` (or `firework_ui::Prop<T>`) and `BuildContext` are allowed as arguments
   = note: `Prop<T>` in arguments acts as a 'functional prop', typically used for passing references or transient data
   = note: functional props are guaranteed to be `Some` only during `Build`, `Navigate`, or full tree updates
   = help: wrap the type in a Prop: `Prop<{}>`
   = note: for more information, see: [WORK IN PROGRESS]
";

pub const COMPONENT_FLASH_MULTIPLE_CONTEXT_ERROR: &str = "\
error[FE025]: multiple `BuildContext` arguments found
   = note: the Firework compiler requires exactly one primary context to be defined
   = help: remove redundant context arguments; only the second argument can be a `BuildContext`
   = help: expected signature: `fn flash(&mut self, context: BuildContext, ...)`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Асинхронный спарк требует наличия фичи async
pub const SPARK_ASYNC_FEATURE_ERROR: &str = "\
error[FE026]: async spark requires the `async` feature to be enabled
   = note: async sparks create asynchronous tasks that run on an async runtime
   = help: add `features = [\"async\"]` to your firework dependency in Cargo.toml
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Неверный синтаксис асинхронного спарка
pub const SPARK_ASYNC_SYNTAX_ERROR: &str = "\
error[FE027]: invalid syntax for async spark initialization
   = note: expected `spark!(value, |bridge, ...| async move { ... })`
   = note: the closure must be `async move` and take `bridge` as its first argument
   = help: example: `spark!(42, |bridge, ctx: Context| async move { ctx.process().await });`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Второй аргумент должен быть замыканием
pub const SPARK_ASYNC_CLOSURE_ERROR: &str = "\
error[FE028]: second argument must be a closure
   = note: async spark expects a closure that will be executed when the spark is triggered
   = help: change the second argument to `|bridge, ...| async move { ... }`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Замыкание должно быть async
pub const SPARK_ASYNC_KEYWORD_ERROR: &str = "\
error[FE029]: closure must be marked as `async`
   = note: async sparks require asynchronous execution
   = help: add `async` before the closure body: `|bridge| async move { ... }`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Замыкание должно быть move
pub const SPARK_ASYNC_MOVE_ERROR: &str = "\
error[FE030]: closure must be marked as `move`
   = note: async sparks need to take ownership of captured variables for safe async execution
   = help: add `move` after the closure parameters: `|bridge| async move { ... }`
   = note: for more information, see: [WORK IN PROGRESS]
";

pub const COMPONENT_GENERIC_NAME_CONFLICT_ERROR: &str = "\
error[FE031]: single uppercase letter identifiers are reserved for generic parameters
   = note: names like `T`, `K`, or `V` are used to declare generics in `component! { target: Component, T: Trait }`
   = help: use a descriptive name for fields and props, e.g., `data`, `value`, or `state`
   = help: if you intended to declare a generic parameter, ensure it is in the correct section of the macro
   = note: for more information, see: [WORK IN PROGRESS]
";

pub const COMPONENT_RESERVED_NAME_ERROR: &str = "\
error[FE032]: `{}` is a reserved name in Firework components
   = note: this name is used internally for layout, rendering, or lifecycle management
   = note: reserved names include: target, position, size, visible, z, set_z, layout, 
           get_z_size, unmount, set_vcanvas, width, height
   = help: choose a different name that does not conflict with system properties
   = help: example: use `my_position` instead of `position`, or `is_visible` instead of `visible`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Таймер нельзя создавать внутри замыкания с использованием on_timeout, так как это
/// ломает жизненный цикл таймера и привязку к родительскому скоупу
pub const TIMER_ON_TIMEOUT_IN_CLOSURE_ERROR: &str = "\
error[FE033]: `on_timeout` cannot be used in timer! {} created inside a closure
   = note: timers created in closures with `on_timeout` capture the closure's environment,
           which may be dropped before the timer fires
   = help: move the timer! {} outside the closure and bind it to a variable
   = help: or remove `on_timeout` and handle the timeout via a separate effect
   = note: example: `let timer = timer! { delay: 1000 }; || { /* ... */ }`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Таймер имеет target, но не имеет output. Некуда записывать результат
pub const TIMER_TARGET_WITHOUT_OUTPUT_ERROR: &str = "\
error[FE034]: timer! {} has `target` but no `output`
   = note: `target` specifies where to write the timer's result, but `output` is missing
   = help: add an `output` field to specify what value to write
   = help: example: `timer! { delay: 1000, target: my_spark, output: 0 }`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Таймер имеет output, но не имеет targetю Некуда его записать
pub const TIMER_OUTPUT_WITHOUT_TARGET_ERROR: &str = "\
error[FE035]: timer! {} has `output` but no `target`
   = note: `output` specifies the value to write, but `target` is missing
   = help: add a `target` field to specify where to write the value
   = help: example: `timer! { delay: 1000, target: my_spark, output: 0 }`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// target таймера должен быть простым именем спарка, без сложных выражений
pub const TIMER_TARGET_SIMPLE_NAME_ERROR: &str = "\
error[FE036]: `target` in timer! {} must be a simple spark name
   = note: `target` only accepts a single identifier referring to a spark variable
   = note: complex expressions like field access, method calls, or arithmetic are not allowed
   = help: assign the expression to a spark first, then pass its name as `target`
   = help: example: `timer! { delay: 1000, target: my_spark, output: 1 }`
   = help: instead of: `timer! { delay: 1000, target: name1 + name2 * func(name3), output: 1 }`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// Атрибут #[capacity(N)] должен принимать только константное целочисленное значение
pub const CAPACITY_INVALID_ARG_ERROR: &str = "\
error[FE037]: `#[capacity(...)]` expects a constant positive integer literal
   = note: capacity is used at compile time to allocate static arrays in `no-alloc` mode
           or pre-allocate `Vec` capacity in standard mode
   = help: pass a single integer literal inside the attribute
   = help: example: `#[capacity(32)] for i in 0..count { ... }`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// В динамических виджетах нельзя смешивать статические и динамические элементы. это нужно
/// для упрощения состояний этих виджетов. Динамический виджет должен иметь единообразный
/// способ построения
pub const WIDGET_STATIC_DYNAMIC_MIX_ERROR: &str = "\
error[FE038]: cannot mix static and dynamic children in a dynamic widget
   = note: a dynamic widget must use either only static children (e.g. `button` in `msegment`)
           or only dynamic children (e.g. `buttons` in `msegment`), but not both
   = help: move static elements into a separate non-dynamic widget, or convert them to dynamic ones
   = help: example: use either `msegment! { button: ..., }` or `msegment! { buttons: ..., }`
   = note: for more information, see: [WORK IN PROGRESS]
";

/// В master! {} отсутствует обязательное поле target, либо оно не является простым
/// идентификатором, чего требует master! {}
pub const MASTER_TARGET_REQUIRED_ERROR: &str = "\
error[FE039]: `master! {}` requires a `target` field
   = note: `master! {}` registers a master screen and must specify the function to be called for it
   = note: `target` must be a single identifier (a function name), not a complex expression
   = help: add a `target` field: `master! { target: my_fn }`
   = help: example: `master! { target: render_master }` instead of `master! { }`
   = note: for more information, see: [WORK IN PROGRESS]
";

pub const MASTER_TARGET_SIGNATURE_ERROR: &str = "\
error[FE040]: invalid signature for master screen target function
   = note: master screen functions must have the signature `fn name(context: MasterContext)`
   = note: the function must not be `unsafe`
   = note: the single parameter must be named `context` and have type `MasterContext`
           (or `firework_ui::MasterContext`)
   = help: change the signature to: `fn name(context: MasterContext)`
   = help: example: `pub fn app(context: MasterContext)` is valid
   = help: example: `pub fn app(ctx: MasterContext)` is invalid (parameter must be named `context`)
   = help: example: `pub unsafe fn app(context: MasterContext)` is invalid (`unsafe` is not allowed)
   = note: for more information, see: [WORK IN PROGRESS]
";

pub fn compile_error_spanned<T: quote::ToTokens>(tokens: T, msg: &str) -> Error {
    Error::new_spanned(tokens, msg)
}
