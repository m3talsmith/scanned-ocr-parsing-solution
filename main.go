package main

import (
	"regexp"
	"encoding/json"
	"io/ioutil"
	"fmt"
	"strconv"
)

type Example struct {
	A string
	B string
	E bool
}

func loadExamples(filename string) []Example {
	jsonData, err := ioutil.ReadFile(filename)
	if err != nil {
		panic(err)
	}
	var examples []Example
	err = json.Unmarshal(jsonData, &examples)
	return examples
}

func validWord(word string) bool {
	pattern := "^([a-zA-Z]+)?([1-9]{1}[0-9]*)?([a-zA-Z]+)?$"
	return regexp.MustCompile(pattern).MatchString(word)
}

func normalizeWord(word string) string {
	var newWord string
	for _, char := range word {
		c := string(char)
		number, err := strconv.Atoi(c)
		if err == nil {
			for i := 0; i < number; i++ {
				newWord += "?"
			}
			continue
		}
		newWord += c
	}
	return newWord
}

func compareWords(word1, word2 string) bool {
	if !validWord(word1) || !validWord(word2) {
		return false
	}
	left := normalizeWord(word1)
	right := normalizeWord(word2)
	if len(left) != len(right) {
		return false
	}
	for i, c := range left {
		if c == '?' {
			continue
		}
		if right[i] == '?' {
			continue
		}
		if c != rune(right[i]) {
			return false
		}
	}
	return true
}

func main() {
	examples := loadExamples("examples.json")
	for i, example := range examples {
		result := compareWords(example.A, example.B)
		if result != example.E {
			fmt.Printf(" [FAILED] %d: %s, %s, expected: %t, got: %t\n", i, example.A, example.B, example.E, result)
		} else {
			fmt.Printf(" [PASSED] %d: %s, %s, %t\n", i, example.A, example.B, result)
		}
	}
}