package main

import (
	"bufio"
	"cmp"
	"fmt"
	"log"
	"os"
	"slices"
	"strconv"
)

type entry struct {
	num   int
	count int
}

func main() {
	path := "input.txt"
	file, err := os.Open(path)

	if err != nil {
		log.Fatalf("opening input: %v", err)
	}

	defer file.Close()

	scanner := bufio.NewScanner(file)

	var nums []int

	for scanner.Scan() {
		line := scanner.Text()
		n, err := strconv.Atoi(line)

		if err != nil {
			panic("not a number: %v")
		}

		nums = append(nums, n)
	}

	if err := scanner.Err(); err != nil {
		log.Fatalf("reading input: %v", err)
	}

	counts := make(map[int]int)

	for _, no := range nums {
		counts[no]++
	}

	entries := make([]entry, 0, len(counts))
	for n, c := range counts {
		entries = append(entries, entry{num: n, count: c})
	}

	slices.SortFunc(entries, func(a, b entry) int {
		if byCount := cmp.Compare(b.count, a.count); byCount != 0 {
			return byCount
		}
		return cmp.Compare(a.num, b.num)
	})

	for _, e := range entries {
		fmt.Printf("%d: %d\n", e.num, e.count)
	}
}
