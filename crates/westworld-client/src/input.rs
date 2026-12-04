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

/// Wire the keyboard and the mouse to an input state. The listeners are
/// attached to the window, so a key released while the pointer is not locked
/// is still seen.
pub fn attach(input: std::rc::Rc<std::cell::RefCell<Input>>, canvas: web_sys::HtmlCanvasElement) {
    let window = web_sys::window().expect("a window");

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
            if !input.borrow().locked {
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
        // camera cannot turn. Once it is locked, a click is an edit.
        let canvas_for_click = canvas.clone();
        let input = input.clone();
        let closure = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            let Ok(event) = event.dyn_into::<MouseEvent>() else {
                return;
            };
            if input.borrow().locked {
                input.borrow_mut().clicks.push(event.button() as u16);
            } else {
                let _ = canvas_for_click.request_pointer_lock();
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
            if input.borrow().locked {
                input.borrow_mut().wheel += event.delta_y().signum() as f32;
            }
        });
        window
            .add_event_listener_with_callback("wheel", closure.as_ref().unchecked_ref())
            .expect("listen for wheel");
        closure.forget();
    }
    {
        let input = input.clone();
        let closure = Closure::<dyn FnMut(Event)>::new(move |_event: Event| {
            let locked = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.pointer_lock_element())
                .is_some();
            input.borrow_mut().locked = locked;
        });
        window
            .add_event_listener_with_callback("pointerlockchange", closure.as_ref().unchecked_ref())
            .expect("listen for pointerlockchange");
        closure.forget();
    }
}
