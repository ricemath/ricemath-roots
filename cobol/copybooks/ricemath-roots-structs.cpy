      *> Structs of ricemath_roots.h, with the C layout (explicit padding).
      *> COMP-2 is double, COMP-1 is float, PIC 9(9) COMP-5 is uint32_t,
      *> PIC S9(9) COMP-5 is int32_t.
       01  RM-OPTIONS.
           05  RM-OPT-XTOL             COMP-2.
           05  RM-OPT-RTOL             COMP-2.
           05  RM-OPT-MAX-ITER         PIC 9(9) COMP-5.
           05  FILLER                  PIC X(4).
       01  RM-OPTIONS-F32.
           05  RM-OPT-XTOL-F32         COMP-1.
           05  RM-OPT-RTOL-F32         COMP-1.
           05  RM-OPT-MAX-ITER-F32     PIC 9(9) COMP-5.
       01  RM-RESULT.
           05  RM-RES-ROOT             COMP-2.
           05  RM-RES-VALUE            COMP-2.
           05  RM-RES-LO               COMP-2.
           05  RM-RES-HI               COMP-2.
           05  RM-RES-ITERATIONS       PIC 9(9) COMP-5.
           05  RM-RES-EVALUATIONS      PIC 9(9) COMP-5.
           05  RM-RES-STOP             PIC S9(9) COMP-5.
           05  FILLER                  PIC X(4).
       01  RM-RESULT-F32.
           05  RM-RES-ROOT-F32         COMP-1.
           05  RM-RES-VALUE-F32        COMP-1.
           05  RM-RES-LO-F32           COMP-1.
           05  RM-RES-HI-F32           COMP-1.
           05  RM-RES-ITERATIONS-F32   PIC 9(9) COMP-5.
           05  RM-RES-EVALUATIONS-F32  PIC 9(9) COMP-5.
           05  RM-RES-STOP-F32         PIC S9(9) COMP-5.
       01  RM-BRACKET.
           05  RM-BRK-LO               COMP-2.
           05  RM-BRK-HI               COMP-2.
           05  RM-BRK-F-LO             COMP-2.
           05  RM-BRK-F-HI             COMP-2.
           05  RM-BRK-EVALUATIONS      PIC 9(9) COMP-5.
           05  FILLER                  PIC X(4).
       01  RM-BRACKET-F32.
           05  RM-BRK-LO-F32           COMP-1.
           05  RM-BRK-HI-F32           COMP-1.
           05  RM-BRK-F-LO-F32         COMP-1.
           05  RM-BRK-F-HI-F32         COMP-1.
           05  RM-BRK-EVALUATIONS-F32  PIC 9(9) COMP-5.
       01  RM-ERROR.
           05  RM-ERR-STATUS           PIC S9(9) COMP-5.
           05  FILLER                  PIC X(4).
           05  RM-ERR-X                COMP-2.
           05  RM-ERR-VALUE            COMP-2.
           05  RM-ERR-LO               COMP-2.
           05  RM-ERR-HI               COMP-2.
           05  RM-ERR-F-LO             COMP-2.
           05  RM-ERR-F-HI             COMP-2.
           05  RM-ERR-REASON           PIC X(64).
       01  RM-ERROR-F32.
           05  RM-ERR-STATUS-F32       PIC S9(9) COMP-5.
           05  RM-ERR-X-F32            COMP-1.
           05  RM-ERR-VALUE-F32        COMP-1.
           05  RM-ERR-LO-F32           COMP-1.
           05  RM-ERR-HI-F32           COMP-1.
           05  RM-ERR-F-LO-F32         COMP-1.
           05  RM-ERR-F-HI-F32         COMP-1.
           05  RM-ERR-REASON-F32       PIC X(64).
      *> Context for the C trampolines of src/trampoline.c: the COBOL
      *> callback program (SET RM-TRAMP-ENTRY TO ENTRY "NAME") and the
      *> pointer it gets as its second argument.
       01  RM-TRAMP-CTX.
           05  RM-TRAMP-ENTRY          USAGE PROCEDURE-POINTER.
           05  RM-TRAMP-USER           USAGE POINTER.
