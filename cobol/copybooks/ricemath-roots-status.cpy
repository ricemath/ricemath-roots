      *> Status codes and constants of ricemath_roots.h.
      *> Every function returns one of these codes as a 32-bit integer.
       78  RM-ROOTS-OK                 VALUE 0.
       78  RM-ROOTS-NO-SIGN-CHANGE     VALUE 1.
       78  RM-ROOTS-NON-FINITE-VALUE   VALUE 2.
       78  RM-ROOTS-INVALID-INPUT      VALUE 3.
       78  RM-ROOTS-ITERATION-LIMIT    VALUE 4.
       78  RM-ROOTS-NULL-POINTER       VALUE 5.
       78  RM-ROOTS-PANIC              VALUE 6.
       78  RM-ROOTS-UNKNOWN-ERROR      VALUE 7.
       78  RM-ROOTS-OVERFLOW           VALUE 8.
      *> Values of the stop field of a result.
       78  RM-ROOTS-STOP-NONE          VALUE 0.
       78  RM-ROOTS-STOP-EXACT-ZERO    VALUE 1.
       78  RM-ROOTS-STOP-TOLERANCE     VALUE 2.
       78  RM-ROOTS-STOP-NO-PROGRESS   VALUE 3.
