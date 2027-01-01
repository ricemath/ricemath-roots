# Worked examples

These examples use root finding for common calculations with units.

## Find a travel time from distance and speed

For a distance of 150 kilometres and a speed of 75 kilometres per hour, solve `distance - speed × time = 0`. The answer is in hours.

```rust
use ricemath_roots::{Options, brent};

let options = Options::<f64>::default();
let root = brent(|time: f64| 150.0 - 75.0 * time, 0.0, 4.0, &options)?;
println!("time = {:.1} hours", root.root);
Ok::<(), ricemath_roots::Error<f64>>(())
```

```python
distance_km = 150.0
speed_km_per_hour = 75.0
time_hours = distance_km / speed_km_per_hour
print(f"time = {time_hours:.1f} hours")
```

Printed result:

```text
time = 2.0 hours
```

The trip takes two hours at that speed.

## Find a spring extension from its load

A spring has stiffness 200 newtons per metre and carries a load of 30 newtons. Solve `stiffness × extension - load = 0`; the root is in metres.

```rust
use ricemath_roots::{Options, brent};

let stiffness_n_per_m = 200.0;
let load_n = 30.0;
let options = Options::<f64>::default();
let root = brent(
    |extension_m: f64| stiffness_n_per_m * extension_m - load_n,
    0.0,
    1.0,
    &options,
)?;
println!("extension = {:.3} metres", root.root);
Ok::<(), ricemath_roots::Error<f64>>(())
```

```python
stiffness_n_per_m = 200.0
load_n = 30.0
extension_m = load_n / stiffness_n_per_m
print(f"extension = {extension_m:.3f} metres")
```

Printed result:

```text
extension = 0.150 metres
```

The spring extends by 0.150 metres under this load.

## Find a cooling time with a derivative

A 90 degree Celsius object cools toward 20 degrees Celsius in a 20 degree room, with a rate constant of 0.1 per minute. Find when it reaches 40 degrees Celsius.

```rust
use ricemath_roots::{Options, newton};

let options = Options::<f64>::default();
let root = newton(
    |time_min: f64| {
        let decay = libm::exp(-0.1 * time_min);
        (20.0 + 70.0 * decay - 40.0, -7.0 * decay)
    },
    0.0,
    30.0,
    10.0,
    &options,
)?;
println!("time = {:.3} minutes", root.root);
Ok::<(), ricemath_roots::Error<f64>>(())
```

```python
import math

initial_c = 90.0
room_c = 20.0
target_c = 40.0
rate_per_minute = 0.1
time_min = -math.log((target_c - room_c) / (initial_c - room_c)) / rate_per_minute
print(f"time = {time_min:.3f} minutes")
```

Printed result:

```text
time = 12.528 minutes
```

The object reaches 40 degrees Celsius after about 12.528 minutes under this cooling model.
