// "1 user" / "2 users": the noun for a count. One home so every stat reads
// the same way. Not here: number formatting.

/** The noun for `n` items; `many` defaults to `one` + "s". */
export const noun = (n: number, one: string, many = `${one}s`) => (n === 1 ? one : many);

/** "3 boxes", "1 box". */
export const counted = (n: number, one: string, many?: string) => `${n} ${noun(n, one, many)}`;
