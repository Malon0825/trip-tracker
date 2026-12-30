// Fills in small things that older Android web views (from Chrome 80) do not have.
if (!(Object as any).hasOwn) (window as any).oldView = true;
if ((window as any).oldView) document.documentElement.classList.add("old");
const def = (o: any, k: string, f: any) => { if (!o[k]) Object.defineProperty(o, k, { value: f, writable: true, configurable: true }); };
for (const C of [Array, String, Int8Array, Uint8Array, Uint16Array, Uint32Array, Int32Array, Float32Array, Float64Array] as any[]) def(C.prototype, "at", function (this: any, n: number) { n = Math.trunc(n) || 0; return this[n < 0 ? this.length + n : n]; });
def(Object, "hasOwn", (o: object, k: PropertyKey) => Object.prototype.hasOwnProperty.call(o, k));
def(String.prototype, "replaceAll", function (this: string, a: any, b: any) { return a instanceof RegExp ? this.replace(a, b) : this.split(a).join(typeof b === "function" ? b(a) : b); });
for (const C of [Element, DocumentFragment, Document] as any[]) def(C.prototype, "replaceChildren", function (this: any, ...n: any[]) { while (this.firstChild) this.removeChild(this.firstChild); this.append(...n); });
def(Promise, "any", (l: Promise<any>[]) => new Promise((ok, no) => { let n = l.length; l.forEach((p) => Promise.resolve(p).then(ok, (e) => --n || no(e))); }));
export {};
