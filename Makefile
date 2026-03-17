CC = gcc
CFLAGS = -Wall -Wextra -O2

quicksort: quicksort.c
	$(CC) $(CFLAGS) -o quicksort quicksort.c

clean:
	rm -f quicksort
