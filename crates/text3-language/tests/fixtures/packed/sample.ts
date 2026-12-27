// Template strings and generics use the external scanner.
interface Point<T extends number = number> { x: T; y: T }
enum Mode { Fast = 1, Slow }
export abstract class Shape implements Iterable<Point> {
  constructor(private readonly name: string, protected pts: Point[] = []) {}
  abstract area(): number;
  *[Symbol.iterator](): Iterator<Point> { yield* this.pts; }
}
type Maybe<T> = T | null | undefined;
export async function load<T>(url: string, init?: RequestInit): Promise<Maybe<T>> {
  const res = await fetch(`${url}?t=${Date.now()}&q=${encodeURIComponent(`a b ${1 + 2}`)}`, init);
  if (!res.ok) { throw new Error(`failed: ${res.status}`); }
  return (await res.json()) as T;
}
const re = /ab+c/gi, n = 0x1f_ff, s = 'it\'s';
let v = obj?.a?.[0] ?? (n as unknown as string);
