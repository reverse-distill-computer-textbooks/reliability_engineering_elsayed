# Appendix A · Evaluating the gamma function

Use a tested special-function implementation rather than interpolating a printed table by eye. For a positive integer n, Γ(n) = (n−1)!, so Γ(4) = 6 is a useful implementation check. Evaluate log-gamma when the calculation later takes a ratio of large gamma values. Check whether the surrounding probability formula expects the complete or incomplete gamma function.
