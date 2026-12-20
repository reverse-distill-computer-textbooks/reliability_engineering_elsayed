# Appendix F · Selecting indexed coefficients

The coefficient label bᵢ is local to the estimator that defines it. Retrieve the estimator, index order and normalization from the associated derivation before using these coefficients; do not assume they are generic weights. In an implementation, first check that a coefficient row has the required length and that index i matches the intended observation.
