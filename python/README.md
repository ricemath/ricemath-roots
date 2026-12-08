# pyrmathroots

Root finders for f64 and f32 (bisection, Brent, TOMS 748, Chandrupatla, ITP, Ridders, Newton,
Halley and bracket expansion) through the C library of
[ricemath-roots](https://github.com/ricemath/ricemath-roots-rust). The wheel holds the C library,
and the package loads it with `ctypes`. There is no runtime dependency.

```sh
pip install pyrmathroots
```

```python
import pyrmathroots as r

root = r.brent(lambda x: x * x - 2.0, 0.0, 2.0)
print(root.root)
```

Licence: MIT OR Apache-2.0.
