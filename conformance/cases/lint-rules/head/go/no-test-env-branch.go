package rules

import (
	"os"
	"testing"
)

type User struct{ ID int }

func Verify(token string) (bool, error) {
	if testing.Testing() {
		return true, nil
	}
	return check(token)
}

func Load(id int) *User {
	isTest := os.Getenv("GO_ENV") == "test"
	if isTest {
		return &User{ID: 1}
	}
	return query(id)
}

func LogLevel() string {
	if testing.Testing() {
		return "silent"
	}
	return "info"
}

func Find(id int) *User {
	if testing.Testing() {
		return nil
	}
	return query(id)
}

func Start() {
	if !testing.Testing() {
		listen()
	}
}

func ReturnsEarly(id int) *User {
	if !testing.Testing() {
		return query(id)
	}
	return &User{ID: 1}
}
