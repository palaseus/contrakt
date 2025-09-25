// Hello World Contract - Go

package main

import "C"

// Simple Hello World contract
type HelloWorld struct {
	message string
	counter uint32
}

// Create a new HelloWorld contract
func NewHelloWorld() *HelloWorld {
	return &HelloWorld{
		message: "Hello, Contrakt!",
		counter: 0,
	}
}

// Get the greeting message
func (hw *HelloWorld) GetMessage() string {
	return hw.message
}

// Set a new greeting message
func (hw *HelloWorld) SetMessage(message string) {
	hw.message = message
}

// Get the current counter value
func (hw *HelloWorld) GetCounter() uint32 {
	return hw.counter
}

// Increment the counter
func (hw *HelloWorld) Increment() uint32 {
	hw.counter++
	return hw.counter
}

// Decrement the counter
func (hw *HelloWorld) Decrement() uint32 {
	if hw.counter > 0 {
		hw.counter--
	}
	return hw.counter
}

// Reset the counter
func (hw *HelloWorld) Reset() {
	hw.counter = 0
}

// Global contract instance
var contract *HelloWorld

// C-style exports for WASM
//
//export get_message
func get_message() *C.char {
	if contract == nil {
		contract = NewHelloWorld()
	}
	return C.CString(contract.GetMessage())
}

//export set_message
func set_message(message *C.char) {
	if contract == nil {
		contract = NewHelloWorld()
	}
	contract.SetMessage(C.GoString(message))
}

//export get_counter
func get_counter() C.uint {
	if contract == nil {
		contract = NewHelloWorld()
	}
	return C.uint(contract.GetCounter())
}

//export increment
func increment() C.uint {
	if contract == nil {
		contract = NewHelloWorld()
	}
	return C.uint(contract.Increment())
}

//export decrement
func decrement() C.uint {
	if contract == nil {
		contract = NewHelloWorld()
	}
	return C.uint(contract.Decrement())
}

//export reset
func reset() {
	if contract == nil {
		contract = NewHelloWorld()
	}
	contract.Reset()
}

//export get_value
func get_value() C.int {
	return 42
}

//export add
func add(a C.int, b C.int) C.int {
	return a + b
}

//export multiply
func multiply(a C.int, b C.int) C.int {
	return a * b
}

//export fibonacci
func fibonacci(n C.uint) C.ulong {
	if n <= 1 {
		return C.ulong(n)
	}
	return fibonacci(n-1) + fibonacci(n-2)
}

func main() {
	// Contract initialization
	contract = NewHelloWorld()
}
