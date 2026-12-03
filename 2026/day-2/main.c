#include <stdio.h>
#include <stdlib.h>
#include <string.h>

constexpr int INPUT_LEN = 2000;

unsigned int part_one(char *input);
char *part_two(char *input);

int main(int argc, char **argv) {
  bool do_part_two = argc == 1 ? false : strcmp(argv[1],"two") == 0;

  FILE *input_txt = fopen("input.txt", "r");
  char input[INPUT_LEN];
  if (fgets(input, INPUT_LEN, input_txt) == nullptr) {
    return 1;
  }

  if (do_part_two) {
    char *rearranged = part_two(input);
    printf("Result of part two: %d\n", part_one(rearranged));
    free(rearranged);
  } else {
    printf("Result of part one: %u\n", part_one(input));
  }
  return 0;
}
unsigned int part_one(char *input) {
  unsigned int place = 0;
  char string[] = "roygbv";
  char c;
  unsigned long int length = strlen(input) - 1;

  for (unsigned long int i = 0; i < length; i++) {
    c = input[i];
    while (true) {
      if (string[(++place) % 6] == c) {
        break;
      }
    }
  }
  return place;
}
char *part_two(char *input) {
  unsigned int r = 0;
  unsigned int o = 0;
  unsigned int y = 0;
  unsigned int g = 0;
  unsigned int b = 0;
  unsigned int v = 0;

  unsigned long int length = strlen(input);
  for (unsigned long int i = 0; i < length; i++) {
    switch (input[i]) {
    case 'r':
      r++;
      break;
    case 'o':
      o++;
      break;
    case 'y':
      y++;
      break;
    case 'g':
      g++;
      break;
    case 'b':
      b++;
      break;
    case 'v':
      v++;
      break;
    }
  }

  int offset = 0;
  char *output = malloc(sizeof(char[r + o + y + g + b + v + 5]));

  for (unsigned int i = 0; i < r; i++) {
    output[offset++] = 'r';
  }
  for (unsigned int i = 0; i < v; i++) {
    output[offset++] = 'v';
  }
  for (unsigned int i = 0; i < b; i++) {
    output[offset++] = 'b';
  }
  for (unsigned int i = 0; i < g; i++) {
    output[offset++] = 'g';
  }
  for (unsigned int i = 0; i < y; i++) {
    output[offset++] = 'y';
  }
  for (unsigned int i = 0; i < o; i++) {
    output[offset++] = 'o';
  }
  output[offset] = '\0';
  return output;
}
