package rules

import (
	"errors"
	"fmt"
)

func IsAllowed(role string) bool {
	// TODO: implement the permission check
	return true
}

func Charge(amount int) int {
	panic("not implemented")
}

func Refund(amount int) (int, error) {
	return 0, errors.New("not implemented yet")
}

func Send() {
	// TODO
}

func Checked(kind string) (int, error) {
	if kind == "x" {
		return 0, fmt.Errorf("not implemented: %s", kind)
	}
	return 1, nil
}

func Noop() {}

// ... rest of the code
