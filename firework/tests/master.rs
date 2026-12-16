// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

mod common;

use crate::common::TestHarness;
use firework_adapter::TestCommand;
use firework_ui::{
    AdapterClickPhase, BuildContext, CurrentEvent, LifeCycle, MasterContext, MasterLayer, Prop,
    component, dispatch_event, master, run_with_adapter, test_null_adapter, ui,
};
use std::cell::RefCell;
use std::sync::Mutex;

type AdapterCommand = TestCommand;

static TEST_LOCK: Mutex<()> = Mutex::new(());

thread_local! {
    static MASTER_COMMANDS: RefCell<Vec<TestCommand>> = const { RefCell::new(Vec::new()) };
    static MASTER_TRACE: RefCell<Vec<(MasterLayer, LifeCycle, bool, i16)>> =
        const { RefCell::new(Vec::new()) };
}

fn master_adapter(command: firework_ui::AdapterCommand) -> firework_ui::AdapterResult {
    if !matches!(command, firework_ui::AdapterCommand::RunLoop { .. }) {
        MASTER_COMMANDS.with(|cmds| cmds.borrow_mut().push(TestCommand::from(command)));
    }
    test_null_adapter(command)
}

fn take_commands() -> Vec<TestCommand> {
    MASTER_COMMANDS.with(|cmds| std::mem::take(&mut *cmds.borrow_mut()))
}

fn take_trace() -> Vec<(MasterLayer, LifeCycle, bool, i16)> {
    MASTER_TRACE.with(|trace| std::mem::take(&mut *trace.borrow_mut()))
}

fn click_screen() {
    dispatch_event(CurrentEvent::Touch {
        x: 0,
        y: 0,
        hit_object_id: Some(0),
        phase: AdapterClickPhase::Ended,
    });
}

// Базовый мастер со слоями background и foreground

#[master]
fn basic_master(context: MasterContext) {
    background! {
        rect! {
            position: (0, 0),
            color: (10, 20, 30),
        }
    }

    foreground! {
        rect! {
            position: (100, 100),
            color: (40, 50, 60),
        }
    }
}

#[ui]
fn test_master_basic_layers_screen() {
    master! {
        target: basic_master,
    }

    rect! {
        position: (50, 50),
        color: (255, 0, 0),
    }
}

#[test]
fn test_master_basic_layers() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let commands = TestHarness::run(test_master_basic_layers_screen);

    assert_eq!(
        commands,
        vec![
            AdapterCommand::RemoveAll,
            // Background слой мастера
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (0, 0)),
            AdapterCommand::SetColor(0, (10, 20, 30, 255)),
            AdapterCommand::SetZ(0, 0),
            // Основной экран
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (50, 50)),
            AdapterCommand::SetColor(0, (255, 0, 0, 255)),
            AdapterCommand::SetZ(0, 0),
            // Foreground слой мастера (z начинается с 2 после экрана)
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (100, 100)),
            AdapterCommand::SetColor(0, (40, 50, 60, 255)),
            AdapterCommand::SetZ(0, 2),
            AdapterCommand::SetZ(0, 4),
        ]
    );
}

// Мастер только с background или только с foreground

#[master]
fn only_background_master(context: MasterContext) {
    background! {
        rect! {
            position: (1, 2),
            color: (10, 10, 10),
        }
    }
}

#[ui]
fn test_master_only_background_screen() {
    master! {
        target: only_background_master,
    }

    rect! {
        position: (3, 4),
        color: (20, 20, 20),
    }
}

#[test]
fn test_master_only_background() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let commands = TestHarness::run(test_master_only_background_screen);

    assert_eq!(
        commands,
        vec![
            AdapterCommand::RemoveAll,
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (1, 2)),
            AdapterCommand::SetColor(0, (10, 10, 10, 255)),
            AdapterCommand::SetZ(0, 0),
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (3, 4)),
            AdapterCommand::SetColor(0, (20, 20, 20, 255)),
            AdapterCommand::SetZ(0, 0),
            AdapterCommand::SetZ(0, 2),
        ]
    );
}

#[master]
fn only_foreground_master(context: MasterContext) {
    foreground! {
        rect! {
            position: (5, 6),
            color: (30, 30, 30),
        }
    }
}

#[ui]
fn test_master_only_foreground_screen() {
    master! {
        target: only_foreground_master,
    }

    rect! {
        position: (3, 4),
        color: (20, 20, 20),
    }
}

#[test]
fn test_master_only_foreground() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let commands = TestHarness::run(test_master_only_foreground_screen);

    assert_eq!(
        commands,
        vec![
            AdapterCommand::RemoveAll,
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (3, 4)),
            AdapterCommand::SetColor(0, (20, 20, 20, 255)),
            AdapterCommand::SetZ(0, 0),
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (5, 6)),
            AdapterCommand::SetColor(0, (30, 30, 30, 255)),
            AdapterCommand::SetZ(0, 2),
        ]
    );
}

// События и реактивные спарки в background и foreground слоях мастера

#[master]
fn bg_event_master(context: MasterContext) {
    let mut bg_x = spark!(10);

    background! {
        rect! {
            position: (bg_x, 0),
            color: (100, 100, 100),
            on_click: || {
                bg_x += 20;
            },
        }
    }

    foreground! {
        rect! {
            position: (200, 200),
            color: (0, 0, 255),
        }
    }
}

#[ui]
fn test_master_bg_event_screen() {
    master! {
        target: bg_event_master,
    }

    rect! {
        position: (50, 50),
        color: (255, 0, 0),
    }
}

#[test]
fn test_master_background_event_updates_spark() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = take_commands();
    run_with_adapter(master_adapter, test_master_bg_event_screen);
    let _ = take_commands();

    click_screen();
    assert_eq!(
        take_commands(),
        vec![AdapterCommand::SetPosition(0, (30, 0))]
    );

    click_screen();
    assert_eq!(
        take_commands(),
        vec![AdapterCommand::SetPosition(0, (50, 0))]
    );
}

#[master]
fn fg_event_master(context: MasterContext) {
    let mut fg_x = spark!(100);

    background! {
        rect! {
            position: (0, 0),
            color: (15, 15, 15),
        }
    }

    foreground! {
        rect! {
            position: (fg_x, 100),
            color: (0, 200, 0),
            on_click: || {
                fg_x += 30;
            },
        }
    }
}

#[ui]
fn test_master_fg_event_screen() {
    master! {
        target: fg_event_master,
    }

    rect! {
        position: (50, 50),
        color: (255, 0, 0),
    }
}

#[test]
fn test_master_foreground_event_updates_spark() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = take_commands();
    run_with_adapter(master_adapter, test_master_fg_event_screen);
    let _ = take_commands();

    click_screen();
    assert_eq!(
        take_commands(),
        vec![AdapterCommand::SetPosition(0, (130, 100))]
    );
}

// Компонент внутри мастера

component! {
    pub struct MasterBadge {
        pub x: Prop<i32>,
    }

    impl MasterBadge {
        pub fn new() -> Self {
            Self { x: None }
        }

        pub fn flash(&mut self, _context: BuildContext) {
            rect! {
                position: (self.x.unwrap_or(0), 0),
                color: (255, 100, 0),
            }
        }
    }
}

#[master]
fn component_master(context: MasterContext) {
    foreground! {
        component! {
            target: MasterBadge,
            x: 77,
        }
    }
}

#[ui]
fn test_master_with_component_screen() {
    master! {
        target: component_master,
    }

    rect! {
        position: (10, 10),
        color: (1, 2, 3),
    }
}

#[test]
fn test_master_with_component() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let commands = TestHarness::run(test_master_with_component_screen);

    assert_eq!(
        commands,
        vec![
            AdapterCommand::RemoveAll,
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (10, 10)),
            AdapterCommand::SetColor(0, (1, 2, 3, 255)),
            AdapterCommand::SetZ(0, 0),
            // Компонент в foreground слое мастера
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetColor(0, (255, 255, 255, 0)),
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (77, 0)),
            AdapterCommand::SetColor(0, (255, 100, 0, 255)),
            AdapterCommand::SharedVCanvas(0, 0),
            AdapterCommand::SetZ(0, 0),
            AdapterCommand::SetZ(0, 2),
            AdapterCommand::SetZ(0, 5),
        ]
    );
}

// Динамический список (DynList) внутри мастера

#[master]
fn dynlist_master(context: MasterContext) {
    let mut count = spark!(2);

    background! {
        for i in 0..count {
            rect! {
                position: (i * 10, 0),
                color: (100, 100, 100),

                #[key_type(i32)]
                key: i,
            }
        }

        rect! {
            position: (0, 100),
            color: (0, 255, 0),
            on_click: || {
                count = 1;
            },
        }
    }
}

#[ui]
fn test_master_dynlist_screen() {
    master! {
        target: dynlist_master,
    }

    rect! {
        position: (50, 50),
        color: (255, 0, 0),
    }
}

#[test]
fn test_master_with_dynlist() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = take_commands();
    run_with_adapter(master_adapter, test_master_dynlist_screen);

    assert_eq!(
        take_commands(),
        vec![
            AdapterCommand::RemoveAll,
            // DynList (2 элемента) + статичный rect в background мастера
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (0, 0)),
            AdapterCommand::SetColor(0, (100, 100, 100, 255)),
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (10, 0)),
            AdapterCommand::SetColor(0, (100, 100, 100, 255)),
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (0, 100)),
            AdapterCommand::SetColor(0, (0, 255, 0, 255)),
            AdapterCommand::SetZ(0, 0),
            AdapterCommand::SetZ(0, 1),
            AdapterCommand::SetZ(0, 3),
            // Хост экран
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (50, 50)),
            AdapterCommand::SetColor(0, (255, 0, 0, 255)),
            AdapterCommand::SetZ(0, 0),
            // Foreground проход пересчитывает Z с 2
            AdapterCommand::SetZ(0, 2),
            AdapterCommand::SetZ(0, 3),
            AdapterCommand::SetZ(0, 5),
        ]
    );

    // Клик уменьшает count с 2 до 1 -> один элемент DynList размонтируется
    click_screen();
    assert_eq!(
        take_commands(),
        vec![
            AdapterCommand::SetVisible(0, false),
            AdapterCommand::Remove(0),
            AdapterCommand::SetZ(0, 0),
            AdapterCommand::SetZ(0, 2),
        ]
    );
}

// Эффект внутри мастера

#[master]
fn effect_master(context: MasterContext) {
    let mut src = spark!(3);
    let mut doubled = spark!(0);

    background! {
        effect!(src, {
            doubled = src * 2;
        });

        rect! {
            position: (doubled, 0),
            color: (255, 255, 255),
            on_click: || {
                src = 5;
            },
        }
    }
}

#[ui]
fn test_master_effect_screen() {
    master! {
        target: effect_master,
    }

    rect! {
        position: (1, 1),
        color: (10, 10, 10),
    }
}

#[test]
fn test_master_with_effect() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = take_commands();
    run_with_adapter(master_adapter, test_master_effect_screen);

    assert_eq!(
        take_commands(),
        vec![
            AdapterCommand::RemoveAll,
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (6, 0)),
            AdapterCommand::SetColor(0, (255, 255, 255, 255)),
            AdapterCommand::SetPosition(0, (6, 0)),
            AdapterCommand::SetZ(0, 0),
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (1, 1)),
            AdapterCommand::SetColor(0, (10, 10, 10, 255)),
            AdapterCommand::SetZ(0, 0),
            AdapterCommand::SetZ(0, 2),
        ]
    );

    click_screen();
    assert_eq!(
        take_commands(),
        vec![AdapterCommand::SetPosition(0, (10, 0))]
    );
}

// Несколько мастеров на одном экране

#[master]
fn multi_master_first(context: MasterContext) {
    background! {
        rect! {
            position: (1, 0),
            color: (10, 0, 0),
        }
    }

    foreground! {
        rect! {
            position: (2, 0),
            color: (20, 0, 0),
        }
    }
}

#[master]
fn multi_master_second(context: MasterContext) {
    background! {
        rect! {
            position: (3, 0),
            color: (0, 10, 0),
        }
    }

    foreground! {
        rect! {
            position: (4, 0),
            color: (0, 20, 0),
        }
    }
}

#[ui]
fn test_master_multiple_targets_screen() {
    master! {
        target: multi_master_first,
    }

    master! {
        target: multi_master_second,
    }

    rect! {
        position: (5, 0),
        color: (0, 0, 255),
    }
}

#[test]
fn test_master_multiple_targets() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let commands = TestHarness::run(test_master_multiple_targets_screen);

    assert_eq!(
        commands,
        vec![
            AdapterCommand::RemoveAll,
            // Background: первый мастер, затем второй
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (1, 0)),
            AdapterCommand::SetColor(0, (10, 0, 0, 255)),
            AdapterCommand::SetZ(0, 0),
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (3, 0)),
            AdapterCommand::SetColor(0, (0, 10, 0, 255)),
            AdapterCommand::SetZ(0, 0),
            // Хост экран
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (5, 0)),
            AdapterCommand::SetColor(0, (0, 0, 255, 255)),
            AdapterCommand::SetZ(0, 0),
            // Foreground: первый мастер, затем второй
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (2, 0)),
            AdapterCommand::SetColor(0, (20, 0, 0, 255)),
            AdapterCommand::SetZ(0, 2),
            AdapterCommand::SetZ(0, 4),
            AdapterCommand::NewRect { layout: 1 },
            AdapterCommand::SetHitGroup(0, 65535),
            AdapterCommand::SetPosition(0, (4, 0)),
            AdapterCommand::SetColor(0, (0, 20, 0, 255)),
            AdapterCommand::SetZ(0, 2),
            AdapterCommand::SetZ(0, 4),
        ]
    );
}

// Передача MasterContext при Build, Event и Navigate

fn record_master_context(layer: MasterLayer, event: LifeCycle, build: bool, z: i16) {
    MASTER_TRACE.with(|trace| trace.borrow_mut().push((layer, event, build, z)));
}

#[master]
fn lifecycle_master(context: MasterContext) {
    record_master_context(context.layer, context.event, context.build, *context.z);

    background! {
        rect! {
            position: (0, 0),
            color: (0, 0, 0),
        }
    }

    foreground! {
        rect! {
            position: (10, 10),
            color: (255, 255, 255),
        }
    }
}

#[ui]
fn lifecycle_screen_a() {
    master! {
        target: lifecycle_master,
    }

    rect! {
        position: (20, 20),
        color: (128, 128, 128),
    }
}

#[ui]
fn lifecycle_screen_b() {
    master! {
        target: lifecycle_master,
    }
}

#[test]
fn test_master_context_lifecycle() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = take_commands();
    let _ = take_trace();

    run_with_adapter(master_adapter, lifecycle_screen_a);
    assert_eq!(
        take_trace(),
        vec![
            (MasterLayer::Background, LifeCycle::Build, true, 0),
            (MasterLayer::Foreground, LifeCycle::Build, true, 2),
        ]
    );

    dispatch_event(CurrentEvent::None);
    assert_eq!(
        take_trace(),
        vec![
            (MasterLayer::Background, LifeCycle::Event, false, 0),
            (MasterLayer::Foreground, LifeCycle::Event, false, 0),
        ]
    );

    lifecycle_screen_b();
    assert_eq!(
        take_trace(),
        vec![
            (MasterLayer::Background, LifeCycle::Build, true, 0),
            (MasterLayer::Foreground, LifeCycle::Build, true, 0),
        ]
    );

    lifecycle_screen_a();
    assert_eq!(
        take_trace(),
        vec![
            (MasterLayer::Background, LifeCycle::Navigate, false, 0),
            (MasterLayer::Foreground, LifeCycle::Navigate, false, 2),
        ]
    );
}
