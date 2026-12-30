// The same small fill-ins for the map's worker on older web views.
(function () { function d(o, k, f) { if (!o[k]) Object.defineProperty(o, k, { value: f, writable: true, configurable: true }); }
[Array, String, Int8Array, Uint8Array, Uint16Array, Uint32Array, Int32Array, Float32Array, Float64Array].forEach(function (C) { d(C.prototype, "at", function (n) { n = Math.trunc(n) || 0; return this[n < 0 ? this.length + n : n]; }); });
d(Object, "hasOwn", function (o, k) { return Object.prototype.hasOwnProperty.call(o, k); });
d(String.prototype, "replaceAll", function (a, b) { return a instanceof RegExp ? this.replace(a, b) : this.split(a).join(b); }); })();
