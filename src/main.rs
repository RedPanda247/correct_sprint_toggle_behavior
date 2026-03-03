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

    // let macro_state = Arc::new(Mutex::new(true));

    let macro_state = Arc::new(AtomicBool::new(true));

    let virtual_sprint_state = Arc::new(AtomicBool::new(false));

    let x = Arc::new(Mutex::new(4));

    let mut macro_state_clone = Arc::clone(&macro_state);

    // let movement_keys_state_clone = Arc::clone(&movement_keys_state);

    let test_state = Arc::new(AtomicBool::new(false));

    grab(move |event| match event.event_type {
        EventType::KeyPress(key) => {
            println!("Pressed: {:?}", &key);
            // if key == Key::KeyL {
            //     if !test_state.load(Ordering::Relaxed) {
            //         test_state.store(true, Ordering::Relaxed);
            //         simulate(&EventType::KeyPress(Key::ShiftLeft)).unwrap();
            //     }

            //     return None;
            // }

            if key == Key::KeyL {
                simulate(&EventType::KeyPress(Key::ShiftLeft)).unwrap();
                return None;
            }

            Some(event)
        }
        EventType::KeyRelease(key) => {
            println!("Released: {:?}", &key);
            // if key == Key::KeyL {
            //     test_state.store(false, Ordering::Relaxed);
            //     simulate(&EventType::KeyRelease(Key::ShiftLeft)).unwrap();
            //     return None;
            // }

            if key == Key::KeyL {
                simulate(&EventType::KeyRelease(Key::ShiftLeft)).unwrap();
                return None;
            }

            Some(event)
        }
        _ => Some(event),
    })
    .unwrap();

    grab(move |event| {
        let mut send_shift_release = false;

        match event.event_type {
            EventType::KeyPress(key) => {
                // If macro toggle key was pressed
                if key == toggle_macro_key {
                    // Toggle AtomicBool
                    macro_state.fetch_xor(true, Ordering::Relaxed);
                }

                // Skip early if not active
                if !macro_state.load(Ordering::Relaxed) {
                    return Some(event);
                }

                let mut movement_keys_state_clone = movement_keys_state.lock().unwrap();

                for (i, movement_key) in movement_keys.iter().enumerate() {
                    // If the key pressed is a movement key and that key is not currently pressed
                    if key == *movement_key && !movement_keys_state_clone[i] {
                        movement_keys_state_clone[i] = true;
                    }
                }

                // If sprint key just pressed and at least one movement key is pressed
                // if key == sprint_key && !virtual_sprint_state.load(Ordering::Relaxed) && movement_keys_state_clone.iter().any(|&v| v == true) {
                //     virtual_sprint_state.store(true, Ordering::Relaxed);
                // }
                // dbg!(&virtual_sprint_state.load(Ordering::Relaxed));
                return Some(event);
            }
            EventType::KeyRelease(key) => {
                dbg!(key);

                let mut movement_keys_state_clone = movement_keys_state.lock().unwrap();

                // If any movement key is pressed supress the LeftShift Release event
                if key == sprint_key && movement_keys_state_clone.iter().any(|&v| v == true) {
                    virtual_sprint_state.store(true, Ordering::Relaxed);
                    return None;
                }

                // Check all movement keys if any where released
                for (i, movement_key) in movement_keys.iter().enumerate() {
                    // If the key released is a movement key and that key was pressed
                    if key == *movement_key && movement_keys_state_clone[i] {
                        // Save key state being unpressed
                        movement_keys_state_clone[i] = false;

                        // Check if all are unpressed
                        if movement_keys_state_clone.iter().all(|&v| v == false) {
                            if virtual_sprint_state.load(Ordering::Relaxed) == true {
                                // Send relese ShifLeft event
                                send_shift_release = true;
                                virtual_sprint_state.store(false, Ordering::Relaxed);
                            }
                        }
                    }
                }
            }
            _ => {}
        }

        // Call simulate AFTER lock is dropped
        if send_shift_release {
            dbg!("release");
            simulate(&EventType::KeyRelease(Key::ShiftLeft)).unwrap();
        }
        Some(event)
    })
    .unwrap();

    // listen(move |event| {
    //     match event.event_type {
    //         EventType::KeyPress(key) => {
    //             println!("Key: {:?}, pressed", key);
    //             let x_clone = Arc::clone(&x);
    //             *x_clone.lock().unwrap() = 5;
    //             // println!("{:?}", x)

    //             if key == Key::KeyL {
    //                 simulate(&EventType::KeyPress(Key::ShiftLeft)).unwrap();
    //             }
    //         }
    //         _ => {}
    //     }
    // })
    // .expect("Error");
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
