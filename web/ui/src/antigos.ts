// O pouco que falta nos navegadores de 2021 (iPhone parado no iOS 15.0 a 15.3, Chrome 96 e 97). Vem antes de tudo.
if (typeof structuredClone !== 'function') {
  // aqui só passam objetos simples (o diagrama UML)
  (globalThis as { structuredClone: unknown }).structuredClone = (v: unknown) => (v === undefined ? v : JSON.parse(JSON.stringify(v)));
}
for (const tipo of [Array, String]) {
  if (!('at' in tipo.prototype)) {
    Object.defineProperty((tipo as ArrayConstructor).prototype, 'at', {
      configurable: true,
      writable: true,
      value(this: ArrayLike<unknown>, i: number) {
        const n = Math.trunc(i) || 0;
        return this[n < 0 ? this.length + n : n];
      },
    });
  }
}
if (!Object.hasOwn) Object.defineProperty(Object, 'hasOwn', { configurable: true, writable: true, value: (o: object, k: PropertyKey) => Object.prototype.hasOwnProperty.call(o, k) });

export {};
