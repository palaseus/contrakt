#!/usr/bin/env python3
# Hello World Contract - Python

class HelloWorld:
    """Simple Hello World contract"""
    
    def __init__(self):
        self.message = "Hello, Contrakt!"
        self.counter = 0
    
    def get_message(self):
        """Get the greeting message"""
        return self.message
    
    def set_message(self, message):
        """Set a new greeting message"""
        self.message = message
    
    def get_counter(self):
        """Get the current counter value"""
        return self.counter
    
    def increment(self):
        """Increment the counter"""
        self.counter += 1
        return self.counter
    
    def decrement(self):
        """Decrement the counter"""
        if self.counter > 0:
            self.counter -= 1
        return self.counter
    
    def reset(self):
        """Reset the counter"""
        self.counter = 0

# Global contract instance
contract = HelloWorld()

# C-style exports for WASM
def get_message():
    """Get the greeting message"""
    return contract.get_message()

def set_message(message):
    """Set a new greeting message"""
    contract.set_message(message)

def get_counter():
    """Get the current counter value"""
    return contract.get_counter()

def increment():
    """Increment the counter"""
    return contract.increment()

def decrement():
    """Decrement the counter"""
    return contract.decrement()

def reset():
    """Reset the counter"""
    contract.reset()

def get_value():
    """Get a simple value"""
    return 42

def add(a, b):
    """Add two numbers"""
    return a + b

def multiply(a, b):
    """Multiply two numbers"""
    return a * b

def fibonacci(n):
    """Calculate Fibonacci number"""
    if n <= 1:
        return n
    return fibonacci(n - 1) + fibonacci(n - 2)

if __name__ == "__main__":
    # Contract initialization
    contract = HelloWorld()
