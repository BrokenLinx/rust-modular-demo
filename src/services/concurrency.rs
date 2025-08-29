// FILE: services/concurrency.rs
use std::sync::{Arc, Mutex};
use std::thread;

pub fn run_concurrency_demo() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..5 {
        let counter_clone = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut num = counter_clone.lock().unwrap();
            *num += 1;
        }));
    }

    for h in handles {
        h.join().unwrap();
    }
    println!("Final counter = {:?}", *counter.lock().unwrap());
}
