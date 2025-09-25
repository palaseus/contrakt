// Hello World Smart Contract in Go

package main

import (
	"encoding/json"
	"fmt"
	"strconv"
)

// Counter represents a simple counter contract
type Counter struct {
	Value uint64 `json:"value"`
	Owner string `json:"owner"`
}

// ContractState holds the contract state
type ContractState struct {
	Counter Counter  `json:"counter"`
	Events  []string `json:"events"`
}

// NewCounter creates a new counter instance
func NewCounter(owner string) *Counter {
	return &Counter{
		Value: 0,
		Owner: owner,
	}
}

// GetValue returns the current counter value
func (c *Counter) GetValue() uint64 {
	return c.Value
}

// Increment increments the counter and returns the new value
func (c *Counter) Increment() uint64 {
	c.Value++
	return c.Value
}

// Decrement decrements the counter and returns the new value
func (c *Counter) Decrement() uint64 {
	if c.Value > 0 {
		c.Value--
	}
	return c.Value
}

// GetOwner returns the owner of the counter
func (c *Counter) GetOwner() string {
	return c.Owner
}

// SetValue sets a new value (only owner can do this)
func (c *Counter) SetValue(newValue uint64, caller string) (uint64, error) {
	if caller != c.Owner {
		return 0, fmt.Errorf("only owner can set value")
	}
	c.Value = newValue
	return c.Value, nil
}

// NewContractState creates a new contract state
func NewContractState(owner string) *ContractState {
	return &ContractState{
		Counter: *NewCounter(owner),
		Events:  make([]string, 0),
	}
}

// HandleCall handles contract function calls
func (cs *ContractState) HandleCall(function string, args json.RawMessage) (json.RawMessage, error) {
	switch function {
	case "get_value":
		result := cs.Counter.GetValue()
		return json.Marshal(result)

	case "increment":
		newValue := cs.Counter.Increment()
		cs.Events = append(cs.Events, fmt.Sprintf("Counter incremented to %d", newValue))
		return json.Marshal(newValue)

	case "decrement":
		newValue := cs.Counter.Decrement()
		cs.Events = append(cs.Events, fmt.Sprintf("Counter decremented to %d", newValue))
		return json.Marshal(newValue)

	case "get_owner":
		return json.Marshal(cs.Counter.GetOwner())

	case "set_value":
		var argsMap map[string]interface{}
		if err := json.Unmarshal(args, &argsMap); err != nil {
			return nil, err
		}

		caller, _ := argsMap["caller"].(string)
		valueStr, _ := argsMap["value"].(string)
		newValue, err := strconv.ParseUint(valueStr, 10, 64)
		if err != nil {
			return nil, err
		}

		result, err := cs.Counter.SetValue(newValue, caller)
		if err != nil {
			return nil, err
		}

		cs.Events = append(cs.Events, fmt.Sprintf("Counter set to %d by %s", result, caller))
		return json.Marshal(result)

	default:
		return nil, fmt.Errorf("unknown function: %s", function)
	}
}
