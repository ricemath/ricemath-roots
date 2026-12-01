package roots

type startState[T Float] struct {
	Bracket[T]
	done *Root[T]
}

func eval[T Float](f func(T) T, x T, evaluations *uint32) (T, error) {
	*evaluations++
	value := f(x)
	if !isFinite(value) {
		return 0, &NonFiniteValueError[T]{X: x, Value: value}
	}
	return value, nil
}

func start[T Float](f func(T) T, a, b T, opts Options[T], evaluations *uint32) (startState[T], error) {
	var s startState[T]
	if err := opts.Validate(); err != nil {
		return s, err
	}
	if !isFinite(a) || !isFinite(b) {
		return s, &InvalidInputError{Reason: "the bracket ends must be finite"}
	}
	lo, hi := a, b
	if a > b {
		lo, hi = b, a
	}
	done := func(x, fx T) startState[T] {
		return startState[T]{done: &Root[T]{
			Root: x, Value: fx, Bracket: [2]T{x, x},
			Evaluations: *evaluations, Stop: StopExactZero,
		}}
	}
	flo, err := eval(f, lo, evaluations)
	if err != nil {
		return s, err
	}
	if flo == 0 {
		return done(lo, flo), nil
	}
	fhi, err := eval(f, hi, evaluations)
	if err != nil {
		return s, err
	}
	if fhi == 0 {
		return done(hi, fhi), nil
	}
	if !oppositeSigns(flo, fhi) {
		return s, &NoSignChangeError[T]{Lo: lo, Hi: hi, FLo: flo, FHi: fhi}
	}
	s.Bracket = Bracket[T]{Lo: lo, Hi: hi, FLo: flo, FHi: fhi, Evaluations: *evaluations}
	return s, nil
}
