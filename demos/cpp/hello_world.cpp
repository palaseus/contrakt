// Hello World Contract - C++

#include <iostream>
#include <string>

class HelloWorld {
private:
    std::string message;
    unsigned int counter;
    
public:
    HelloWorld() : message("Hello, Contrakt!"), counter(0) {}
    
    std::string get_message() const {
        return message;
    }
    
    void set_message(const std::string& new_message) {
        message = new_message;
    }
    
    unsigned int get_counter() const {
        return counter;
    }
    
    unsigned int increment() {
        counter++;
        return counter;
    }
    
    unsigned int decrement() {
        if (counter > 0) {
            counter--;
        }
        return counter;
    }
    
    void reset() {
        counter = 0;
    }
};

// Global contract instance
static HelloWorld contract;

// C-style exports for WASM
extern "C" const char* get_message() {
    return contract.get_message().c_str();
}

extern "C" void set_message(const char* message) {
    contract.set_message(std::string(message));
}

extern "C" unsigned int get_counter() {
    return contract.get_counter();
}

extern "C" unsigned int increment() {
    return contract.increment();
}

extern "C" unsigned int decrement() {
    return contract.decrement();
}

extern "C" void reset() {
    contract.reset();
}

extern "C" int get_value() {
    return 42;
}

extern "C" int add(int a, int b) {
    return a + b;
}

extern "C" int multiply(int a, int b) {
    return a * b;
}

extern "C" unsigned long fibonacci(unsigned int n) {
    if (n <= 1) {
        return n;
    }
    return fibonacci(n - 1) + fibonacci(n - 2);
}

int main() {
    // Contract initialization
    return 0;
}
