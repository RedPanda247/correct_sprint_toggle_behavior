use rdev::{Event, EventType, Key, grab, listen, simulate};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

fn main() {
    // Length at runtime unable to change with mutable content
    // Basically an array on the heap with length generated at runtime
    // Creation at runtime allows for adding config file in future
    let movement_keys: Box<[Key]> =
        vec![Key::KeyW, Key::KeyA, Key::KeyS, Key::KeyD].into_boxed_slice();

    let sprint_key = Key::ShiftLeft;

    let toggle_macro_key = Key::BackSlash;

    let movement_keys_state = Arc::new(Mutex::new(
        vec![false; movement_keys.len()].into_boxed_slice(),
    ));

    let macro_state = Arc::new(Mutex::new(true));

    let macro_state = Arc::new(AtomicBool::new(false));





    let x = Arc::new(Mutex::new(4));

    let mut macro_state_clone = Arc::clone(&macro_state);

    // let movement_keys_state_clone = Arc::clone(&movement_keys_state);


    grab(move |event| match event.event_type {
        EventType::KeyPress(key) => {
            // If macro toggle key was pressed
            if key == toggle_macro_key {
                // Toggle AtomicBool
                macro_state.fetch_xor(true, Ordering::Relaxed);
            }

            // let movement_keys_state_clone = movement_keys_state.lock().unwrap();

            Some(event)
        }
        EventType::KeyRelease(key) => Some(event),
        _ => Some(event),
    })
    .unwrap();

    listen(move |event| {
        match event.event_type {
            EventType::KeyPress(key) => {
                println!("Key: {:?}, pressed", key);
                let x_clone = Arc::clone(&x);
                *x_clone.lock().unwrap() = 5;
                // println!("{:?}", x)

                if key == Key::KeyL {
                    simulate(&EventType::KeyPress(Key::ShiftLeft)).unwrap();
                }
            }
            _ => {}
        }
    })
    .expect("Error");
}

struct KeyStates {
    movement_keys: Vec<bool>,
}

fn new_key(id: Key) -> KeyIdentifierState {
    KeyIdentifierState {
        identifier: id,
        state: false,
    }
}

struct Keys {
    movement_keys: Vec<KeyIdentifierState>,
    sprint_key: KeyIdentifierState,
    toggle_key: KeyIdentifierState,
}

struct KeyIdentifierState {
    identifier: Key,
    state: bool,
}
