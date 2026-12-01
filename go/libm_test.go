package roots

import (
 "math"
 "testing"
)

func TestLog2Powers(t *testing.T) {
 for k := -1074; k <= 1023; k++ { if got := log2(math.Ldexp(1,k)); got != float64(k) { t.Fatalf("exponent %d: %g", k, got) } }
 for k := -149; k <= 127; k++ { if got := log2f(float32(math.Ldexp(1,k))); got != float32(k) { t.Fatalf("exponent %d: %g", k, got) } }
}
