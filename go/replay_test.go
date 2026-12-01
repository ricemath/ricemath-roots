package roots

import "testing"

func TestBisectReplayF64(t *testing.T) { t.Logf("%+v", bisectReplay[float64](t, 204)) }
func TestBisectReplayF32(t *testing.T) { t.Logf("%+v", bisectReplay[float32](t, 193)) }
