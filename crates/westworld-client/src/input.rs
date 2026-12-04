//! Keyboard and mouse. The client is an input source (D13): it says what the
//! player wants, and the simulation — its own prediction now, the server's
//! authority later — decides where the body goes.

use std::collections::HashSet;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Event, KeyboardEvent, MouseEvent};

/// What the player is asking for.
#[derive(Default)]
pub struct Input {
    keys: HashSet<String>,
    /// Accumulated mouse movement since the last frame, in pixels.
    pub dx: f32,
    pub dy: f32,
    /// Radians of turn per pixel of mouse movement.
    pub sensitivity: f32,
    /// Is the pointer locked to the canvas?
    pub locked: bool,
    /// The most recent key pressed, for the UI to react to.
    pub pressed: Vec<String>,
    /// Mouse buttons pressed since the last frame, while the pointer was
    /// locked. 0 is the left button, 2 the right.
    pub clicks: Vec<u16>,
    /// Wheel movement since the last frame, in notches.
    pub wheel: f32,
}

impl Input {
    pub fn new() -> Self {
        Self {
            keys: HashSet::new(),
            dx: 0.0,
            dy: 0.0,
            sensitivity: 0.0025,
            locked: false,
            pressed: Vec::new(),
            clicks: Vec::new(),
            wheel: 0.0,
        }
    }

    pub fn key_down(&mut self, code: &str) {
        if self.keys.insert(code.to_string()) {
            self.pressed.push(code.to_string());
        }
    }

    pub fn key_up(&mut self, code: &str) {
        self.keys.remove(code);
    }

    pub fn is_down(&self, code: &str) -> bool {
        self.keys.contains(code)
    }

    /// The movement the keys ask for: forward and strafe, each -1..=1.
    pub fn axes(&self) -> (f32, f32) {
        let mut forward = 0.0;
        let mut strafe = 0.0;
        if self.is_down("KeyW") || self.is_down("ArrowUp") {
            forward += 1.0;
        }
        if self.is_down("KeyS") || self.is_down("ArrowDown") {
            forward -= 1.0;
        }
        if self.is_down("KeyD") || self.is_down("ArrowRight") {
            strafe += 1.0;
        }
        if self.is_down("KeyA") || self.is_down("ArrowLeft") {
            strafe -= 1.0;
        }
        (forward, strafe)
    }

    pub fn jump(&self) -> bool {
        self.is_down("Space")
    }

    pub fn sprint(&self) -> bool {
        self.is_down("ShiftLeft") || self.is_down("ShiftRight")
    }

    /// Take the accumulated mouse movement and the keys pressed since the
    /// last frame.
    pub fn take(&mut self) -> (f32, f32, Vec<String>) {
        let out = (self.dx, self.dy, std::mem::take(&mut self.pressed));
        self.dx = 0.0;
        self.dy = 0.0;
        out
    }

    /// Take the clicks and the wheel movement since the last frame.
    pub fn take_clicks(&mut self) -> (Vec<u16>, f32) {
        let out = (std::mem::take(&mut self.clicks), self.wheel);
        self.wheel = 0.0;
        out
    }
}

/// Is the pointer locked right now?
///
/// The DOM is the authority, not a cached flag. The `pointerlockchange`
/// event is fired **at the document** and it does **not bubble**, so a
/// bubble-phase listener on the window never sees it — a flag that is only
/// ever set from such a listener stays `false` forever even while the
/// browser has the pointer, and the mouse looks dead. Measured 2026-12-04
/// in Chromium: the event's target is `document`, `bubbles` is `false`; the
/// document itself sees it (target phase) and a capture-phase listener on
/// the window sees it, but a bubble-phase listener on the window never
/// does. Hence the listeners below are on the document, and every gate
/// reads the DOM instead of trusting that flag.
fn pointer_is_locked() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.pointer_lock_element())
        .is_some()
}

/// Ask the browser for the pointer lock, and say so when it says no.
///
/// web-sys 0.3.107's `request_pointer_lock` returns nothing, so the promise
/// it produces is dropped on the floor: a refusal (no user gesture, a denied
/// permission, a browser that does not support it) is **silent**, which is
/// how a game can look like it is ignoring the mouse. The promise is caught
/// here and its reason is logged.
fn request_pointer_lock(canvas: &web_sys::HtmlCanvasElement) {
    let Ok(function) =
        js_sys::Reflect::get(canvas.as_ref(), &JsValue::from_str("requestPointerLock"))
            .and_then(|f| f.dyn_into::<js_sys::Function>())
    else {
        return;
    };
    let Ok(promise) = function.call0(canvas.as_ref()) else {
        return;
    };
    let Ok(promise) = promise.dyn_into::<js_sys::Promise>() else {
        return;
    };
    let closure = Closure::<dyn FnMut(JsValue)>::new(move |reason: JsValue| {
        let text = reason
            .as_string()
            .unwrap_or_else(|| format!("{:?}", reason));
        web_sys::console::warn_1(&JsValue::from_str(&format!(
            "pointer lock refused: {text} — the mouse will not look around"
        )));
    });
    // js-sys 0.3.107's `catch` takes the closure itself (`&ScopedClosure`),
    // not a cast of it — the old `.unchecked_ref::<Function>()` spelling is
    // a type error against this js-sys.
    let _ = promise.catch(&closure);
    closure.forget();
}

/// Wire the keyboard and the mouse to an input state. The listeners are
/// attached to the window, so a key released while the pointer is not locked
/// is still seen. The pointer-lock listeners are attached to the **document**,
/// because that is where the browser fires them and they do not bubble.
pub fn attach(input: std::rc::Rc<std::cell::RefCell<Input>>, canvas: web_sys::HtmlCanvasElement) {
    let window = web_sys::window().expect("a window");
    let document = window.document().expect("a document");

    {
        let input = input.clone();
        let closure = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            let Ok(event) = event.dyn_into::<KeyboardEvent>() else {
                return;
            };
            input.borrow_mut().key_down(&event.code());
        });
        window
            .add_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref())
            .expect("listen for keydown");
        closure.forget();
    }
    {
        let input = input.clone();
        let closure = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            let Ok(event) = event.dyn_into::<KeyboardEvent>() else {
                return;
            };
            input.borrow_mut().key_up(&event.code());
        });
        window
            .add_event_listener_with_callback("keyup", closure.as_ref().unchecked_ref())
            .expect("listen for keyup");
        closure.forget();
    }
    {
        let input = input.clone();
        let closure = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            let Ok(event) = event.dyn_into::<MouseEvent>() else {
                return;
            };
            if !pointer_is_locked() {
                return;
            }
            let mut input = input.borrow_mut();
            input.dx += event.movement_x() as f32;
            input.dy += event.movement_y() as f32;
        });
        window
            .add_event_listener_with_callback("mousemove", closure.as_ref().unchecked_ref())
            .expect("listen for mousemove");
        closure.forget();
    }
    {
        // Clicking the canvas takes the mouse: without pointer lock the
        // camera cannot turn. Once it is locked, a click is an edit. The
        // DOM is the authority for "locked": the cached flag only moves
        // when `pointerlockchange` is delivered, and a click must not be
        // swallowed by a flag that has not caught up.
        let canvas_for_click = canvas.clone();
        let input = input.clone();
        let closure = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            let Ok(event) = event.dyn_into::<MouseEvent>() else {
                return;
            };
            if pointer_is_locked() {
                input.borrow_mut().clicks.push(event.button() as u16);
            } else {
                // The helper, not web-sys's `request_pointer_lock`: web-sys
                // drops the promise, so a refusal would be silent.
                request_pointer_lock(&canvas_for_click);
            }
        });
        canvas
            .add_event_listener_with_callback("mousedown", closure.as_ref().unchecked_ref())
            .expect("listen for mousedown");
        closure.forget();
    }
    {
        let input = input.clone();
        let closure = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            let Ok(event) = event.dyn_into::<web_sys::WheelEvent>() else {
                return;
            };
            if pointer_is_locked() {
                input.borrow_mut().wheel += event.delta_y().signum() as f32;
            }
        });
        window
            .add_event_listener_with_callback("wheel", closure.as_ref().unchecked_ref())
            .expect("listen for wheel");
        closure.forget();
    }
    {
        // On the **document**: that is where the browser fires
        // `pointerlockchange`, and it does not bubble, so the bubble-phase
        // listener on the window that used to live here never ran once —
        // the cached `locked` flag stayed false forever and the game
        // ignored every mouse event even while the browser held the
        // pointer. The flag is for the HUD; the gates read the DOM.
        let input = input.clone();
        let closure = Closure::<dyn FnMut(Event)>::new(move |_event: Event| {
            input.borrow_mut().locked = pointer_is_locked();
        });
        document
            .add_event_listener_with_callback("pointerlockchange", closure.as_ref().unchecked_ref())
            .expect("listen for pointerlockchange");
        closure.forget();
    }
    {
        // The event-based half of "say so when it says no": browsers that
        // do not return a promise from `requestPointerLock` (and the
        // unlock-by-browser-UI cases) report here instead.
        let closure = Closure::<dyn FnMut(Event)>::new(move |_event: Event| {
            web_sys::console::warn_1(&JsValue::from_str(
                "pointerlockerror: the browser refused the pointer lock — the mouse will not look around",
            ));
        });
        document
            .add_event_listener_with_callback("pointerlockerror", closure.as_ref().unchecked_ref())
            .expect("listen for pointerlockerror");
        closure.forget();
    }
}
