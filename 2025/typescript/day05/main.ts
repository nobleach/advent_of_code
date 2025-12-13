async function main() {
  const input = Bun.file("./input/input.txt");

  console.log(part1(await input.text()));
}

export function getGoodIngredientSet(
  ranges: Array<Array<number>>,
): Set<number> {
  const freshIngredientSet = new Set<number>();

  ranges.forEach((ingredientRange) => {
    for (let i = ingredientRange[0]; i <= ingredientRange[1]; i++) {
      console.info(
        "DEBUGPRINT[177]: main.ts:14: freshIngredientSet=",
        freshIngredientSet.size,
      );
      freshIngredientSet.add(i);
    }
  });

  return freshIngredientSet;
}

export function part1(input: string): number {
  let freshIngredients = 0;
  const [rawRanges, rawIngredients] = input.trim().split("\n\n");
  const ingredients = rawIngredients
    .trim()
    .split("\n")
    .map((i) => Number(i));

  const ranges = rawRanges
    .trim()
    .split("\n")
    .map((r) => {
      const [lowerStr, upperStr] = r.trim().split("-");

      return [Number(lowerStr), Number(upperStr)];
    });

  const freshIngredientSet = getGoodIngredientSet(ranges);

  ingredients.forEach((ingredient) => {
    if (freshIngredientSet.has(ingredient)) {
      freshIngredients += 1;
    }
  });

  return freshIngredients;
}

main();
