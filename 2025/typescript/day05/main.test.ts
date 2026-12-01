import { describe, expect, it } from "vitest";
import { getGoodIngredientSet, part1 } from "./main";

describe("day05", () => {
  describe("getGoodIngredientSet", () => {
    it("creates a set out of ranges", () => {
      const ranges = [
        [3, 5],
        [10, 14],
        [16, 20],
        [12, 18],
      ];

      const result = getGoodIngredientSet(ranges);

      expect(result).toEqual(
        new Set([3, 4, 5, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]),
      );
    });
  });
  describe("part1", () => {
    it("returns the number of fresh ingredients", () => {
      const input = `3-5
10-14
16-20
12-18

1
5
8
11
17
32`;
      const result = part1(input);

      expect(result).toBe(3);
    });
  });
});
