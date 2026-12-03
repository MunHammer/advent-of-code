#include <stdio.h>
#include <stdlib.h>
#include <string.h>

constexpr bool PART_TWO = true;
constexpr int INPUT_LEN = 2000;

void part_one(char *input);
char *part_two(char *input);

int main(void) {
  FILE *input_txt = fopen("input.txt", "r");
  char input[INPUT_LEN];
  fgets(input, INPUT_LEN, input_txt);
  if (PART_TWO) {
    char *rearranged = part_two(input);
    part_one(rearranged);
    free(rearranged);
  } else {
    part_one(input);
  }
  return 0;
}
void part_one(char *input) {
  int place = 0;
  char string[] = "roygbv";
  char c;
  unsigned long int length = strlen(input);
  for (unsigned long int i = 0; i < length; i++) {
    c = input[i];
    while (true) {
      if (string[(++place) % 6] == c) {
        break;
      }
    }
  }
  printf("\n%d\n", place);
}
char *part_two(char *input) {
  int r = 0;
  int o = 0;
  int y = 0;
  int g = 0;
  int b = 0;
  int v = 0;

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

  // printf("%d\n", );
  int output_thing = 0;
  char *output = malloc(sizeof(char[r + o + y + g + b + v + 5]));

  for (int i = 0; i < r; i++) {
    output[output_thing++] = 'r';
  }
  for (int i = 0; i < v; i++) {
    output[output_thing++] = 'v';
  }
  for (int i = 0; i < b; i++) {
    output[output_thing++] = 'b';
  }
  for (int i = 0; i < g; i++) {
    output[output_thing++] = 'g';
  }
  for (int i = 0; i < y; i++) {
    output[output_thing++] = 'y';
  }
  for (int i = 0; i < o; i++) {
    output[output_thing++] = 'o';
  }
  output[output_thing] = '\0';
  return output;
}
