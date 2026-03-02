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

    let mut movement_keys_state= vec![false; movement_keys.len()].into_boxed_slice();

    for (i, key) in movement_keys.iter().enumerate() {
        println!("{:?}", movement_keys_state[i]);
    }
    movement_keys.iter().enumerate().for_each(|(i, key)| {
        movement_keys_state[i] = !movement_keys_state[i];
    });

    return;

    let macro_keys = Arc::new(Mutex::new(Keys {
        movement_keys: vec![
            new_key(Key::KeyW),
            new_key(Key::KeyA),
            new_key(Key::KeyS),
            new_key(Key::KeyD),
        ],
        sprint_key: new_key(Key::ShiftLeft),
        toggle_key: new_key(Key::BackSlash),
    }));

    let macro_state = Arc::new(Mutex::new(true));

    let x = Arc::new(Mutex::new(4));

    grab(move |event| match event.event_type {
        EventType::KeyPress(key) => {
            let macro_keys_clone = Arc::clone(&macro_keys);

            Some(event)
        }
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
