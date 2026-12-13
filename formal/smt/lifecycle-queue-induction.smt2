; Candidate single-owner queue scalar invariant. Not a Rust refinement proof.
(set-logic QF_LIA)
(declare-const cap Int)
(declare-const len Int)
(declare-const head Int)
(declare-const tail Int)
(declare-const accepted Int)
(declare-const last Int)
(declare-const seq Int)
(declare-const terminal Int)
(declare-const closed Bool)
(declare-const valid Bool)
(define-fun M () Int 18446744073709551615)
(define-fun inv ((n Int) (h Int) (t Int) (a Int) (s Int)) Bool
  (and (<= 0 n) (<= n cap) (<= n a) (<= a s) (<= s M)
       (ite (= cap 0) (and (= h 0) (= t 0))
         (and (<= 0 h) (< h cap) (<= 0 t) (< t cap)
              (or (= t (+ h n)) (= (+ t cap) (+ h n)))))))
(define-fun step ((i Int)) Int (ite (= (+ i 1) cap) 0 (+ i 1)))
(assert (>= cap 0))
(assert (<= cap M))
(assert (inv len head tail accepted last))
(assert (and (<= 0 seq) (<= seq M) (<= 0 terminal) (<= terminal M)))
(define-fun admit () Bool (and (not closed) valid (> seq last) (< len cap)))
(define-fun take () Bool (> len 0))
(define-fun seal () Bool (and (not closed) (>= terminal last)))
(define-fun pn () Int (ite admit (+ len 1) len))
(define-fun pt () Int (ite admit (step tail) tail))
(define-fun pa () Int (ite admit (+ accepted 1) accepted))
(define-fun ps () Int (ite admit seq last))
; Empty initial state is valid for every capacity.
(push)(assert (not (inv 0 0 0 0 0)))(check-sat)(pop)
; Push maintains ring geometry, occupancy and accepted <= last <= MAX.
(push)(assert (not (inv pn head pt pa ps)))(check-sat)(pop)
; Pop maintains geometry and retains cumulative counters.
(push)(assert (not (inv (ite take (- len 1) len) (ite take (step head) head) tail accepted last)))(check-sat)(pop)
; Any rejected push leaves all changed scalar fields untouched.
(push)(assert (not admit))(assert (or (distinct pn len) (distinct pt tail) (distinct pa accepted) (distinct ps last)))(check-sat)(pop)
; Terminal missing positions cannot underflow or exceed MAX.
(push)(assert seal)(assert (or (< (- terminal accepted) 0) (> (- terminal accepted) M)))(check-sat)(pop)
; A closed queue cannot accept or seal again, but pop is unaffected.
(push)(assert closed)(assert (or admit seal))(check-sat)(pop)
; Mutant: admit at full, violating occupancy.
(push)(assert (not closed))(assert valid)(assert (> seq last))(assert (= len cap))(assert (not (inv (+ len 1) head (step tail) (+ accepted 1) seq)))(check-sat)(pop)
; Mutant: advance tail without wrap on an admitted push.
(push)(assert admit)(assert (not (inv (+ len 1) head (+ tail 1) (+ accepted 1) seq)))(check-sat)(pop)
; Mutant: advance sequence cursor on full, violating rejection atomicity.
(push)(assert (not closed))(assert valid)(assert (> seq last))(assert (= len cap))(assert (distinct seq last))(check-sat)(pop)
