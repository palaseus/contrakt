//! Hello World Contract - Rust

use contrakt_sdk::*;

/// Simple Hello World contract
pub struct HelloWorld {
    message: String,
    counter: u32,
}

impl HelloWorld {
    /// Create a new HelloWorld contract
    pub fn new() -> Self {
        Self {
            message: "Hello, Contrakt!".to_string(),
            counter: 0,
        }
    }
    
    /// Get the greeting message
    pub fn get_message(&self) -> &str {
        &self.message
    }
    
    /// Set a new greeting message
    pub fn set_message(&mut self, message: String) {
        self.message = message;
    }
    
    /// Get the current counter value
    pub fn get_counter(&self) -> u32 {
        self.counter
    }
    
    /// Increment the counter
    pub fn increment(&mut self) -> u32 {
        self.counter += 1;
        self.counter
    }
    
    /// Decrement the counter
    pub fn decrement(&mut self) -> u32 {
        if self.counter > 0 {
            self.counter -= 1;
        }
        self.counter
    }
    
    /// Reset the counter
    pub fn reset(&mut self) {
        self.counter = 0;
    }
}

// Global contract instance
static mut CONTRACT: Option<HelloWorld> = None;

// C-style exports for WASM
#[no_mangle]
pub extern "C" fn get_message() -> *const u8 {
    unsafe {
        if CONTRACT.is_none() {
            CONTRACT = Some(HelloWorld::new());
        }
        CONTRACT.as_ref().unwrap().get_message().as_ptr()
    }
}

#[no_mangle]
pub extern "C" fn set_message(message: *const u8, len: usize) {
    unsafe {
        if CONTRACT.is_none() {
            CONTRACT = Some(HelloWorld::new());
        }
        let message_str = std::str::from_utf8_unchecked(std::slice::from_raw_parts(message, len));
        CONTRACT.as_mut().unwrap().set_message(message_str.to_string());
    }
}

#[no_mangle]
pub extern "C" fn get_counter() -> u32 {
    unsafe {
        if CONTRACT.is_none() {
            CONTRACT = Some(HelloWorld::new());
        }
        CONTRACT.as_ref().unwrap().get_counter()
    }
}

#[no_mangle]
pub extern "C" fn increment() -> u32 {
    unsafe {
        if CONTRACT.is_none() {
            CONTRACT = Some(HelloWorld::new());
        }
        CONTRACT.as_mut().unwrap().increment()
    }
}

#[no_mangle]
pub extern "C" fn decrement() -> u32 {
    unsafe {
        if CONTRACT.is_none() {
            CONTRACT = Some(HelloWorld::new());
        }
        CONTRACT.as_mut().unwrap().decrement()
    }
}

#[no_mangle]
pub extern "C" fn reset() {
    unsafe {
        if CONTRACT.is_none() {
            CONTRACT = Some(HelloWorld::new());
        }
        CONTRACT.as_mut().unwrap().reset();
    }
}

#[no_mangle]
pub extern "C" fn get_value() -> i32 {
    42
}

#[no_mangle]
pub extern "C" fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[no_mangle]
pub extern "C" fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

#[no_mangle]
pub extern "C" fn fibonacci(n: u32) -> u64 {
    if n <= 1 {
        n as u64
    } else {
        fibonacci(n - 1) + fibonacci(n - 2)
    }
}
