package rules

import "os"

func Read(path string) ([]byte, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, nil
	}
	return data, nil
}

func Names(path string) []string {
	entries, err := os.ReadDir(path)
	if err != nil {
		return []string{}
	}
	return names(entries)
}

func Cached(path string) ([]byte, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		// No cache yet.
		return nil, nil
	}
	return data, nil
}

func Wrapped(path string) ([]byte, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	return data, nil
}

// Original file unchanged.
func Find(path string) *os.File {
	file, err := os.Open(path)
	if err != nil {
		return nil
	}
	return file
}
