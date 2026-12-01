package roots

import (
 "math"
 "testing"
)

func brentReplay[T Float](t *testing.T, want int, total uint64) {
 t.Helper()
 r := replay(t, func(c caseT[T], p *probe[T], o Options[T]) (Root[T], bool, error) { r,e := Brent(p.f,c.a,c.b,o); return r,true,e }, func(c caseT[T]) uint32 { return 3*bisectionBound(c) })
 if r.rows != want || r.skipped != 0 || r.evaluations >= total { t.Fatalf("report %+v",r) }
 t.Logf("%+v; bisection total %d",r,total)
}
func TestBrentReplayF64(t *testing.T) { brentReplay[float64](t,204,9492) }
func TestBrentReplayF32(t *testing.T) { brentReplay[float32](t,193,6156) }
func TestBrentRejectsInvalidInputsBeforeEvaluation(t *testing.T) {
 o := DefaultOptions[float64]()
 f := func(float64) float64 { t.Fatal("invalid input evaluated"); return 0 }
 for _,x := range []float64{math.NaN(),math.Inf(1),math.Inf(-1)} { _,e := Brent(f,x,1,o); if _,ok := e.(*InvalidInputError); !ok { t.Fatalf("%v",e) } }
 for i:=0;i<3;i++ { bad:=o; switch i { case 0: bad.Xtol=-1; case 1: bad.Rtol=math.NaN(); case 2: bad.MaxIter=0 }; _,e:=Brent(f,0,1,bad); if _,ok:=e.(*InvalidInputError); !ok { t.Fatalf("%v",e) } }
}
