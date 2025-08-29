// mega_template.rs (study file, not meant to compile)

// ===== STRUCTS =====
// Custom data type holding fields (state)
struct Officer {
    id: u32,
    name: String,
}

// ===== IMPL + METHODS =====
impl Officer {
    // Associated function (like constructor)
    pub fn new(id: u32, name: &str) -> Self {
        Self {
            id,
            name: name.to_string(),
        }
    }

    // Method: works on &self
    pub fn display(&self) -> String {
        format!("Officer {}: {}", self.id, self.name)
    }

    // Private helper
    fn format_name(&self) -> String {
        self.name.to_uppercase()
    }
}

// ===== ENUMS =====
enum AuthState {
    LoggedOut,
    LoggedIn(String), // variant carries data
    Locked,
}

// ===== TRAITS =====
trait Describable {
    fn describe(&self) -> String;
}

// Trait impl for enum
impl Describable for AuthState {
    fn describe(&self) -> String {
        match self {
            AuthState::LoggedOut => "Logged out".into(),
            AuthState::LoggedIn(user) => format!("Logged in as {user}"),
            AuthState::Locked => "Locked".into(),
        }
    }
}

// ===== MATCH (pattern matching) =====
fn auth_flow(state: AuthState) {
    match state {
        AuthState::LoggedOut => println!("Show login screen"),
        AuthState::LoggedIn(user) => println!("Welcome {user}"),
        AuthState::Locked => println!("Account locked"),
    }
}

// ===== CONST vs STATIC =====
const PI: f64 = 3.14159; // compile-time constant
static VERSION: &str = "1.0.0"; // global shared reference

// ===== ERROR HANDLING =====
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err("Division by zero".into())
    } else {
        Ok(a / b)
    }
}

fn safe_lookup(items: &[i32], index: usize) -> Option<i32> {
    items.get(index).cloned()
}

// ===== CONCURRENCY =====
use std::sync::{Arc, Mutex};
use std::thread;

fn concurrency_demo() {
    // THREAD
    let handle = thread::spawn(|| println!("Hello from thread"));
    handle.join().unwrap();

    // ARC + MUTEX
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..5 {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut num = c.lock().unwrap();
            *num += 1;
        }));
    }

    for h in handles {
        h.join().unwrap();
    }
    println!("Counter = {}", *counter.lock().unwrap());
}

// ===== IF vs MATCH =====
fn check_number(x: i32) {
    if x == 1 {
        println!("One");
    } else {
        println!("Something else");
    }

    match x {
        1 => println!("One"),
        2 | 3 => println!("Two or three"),
        _ => println!("Other number"),
    }
}
