# Appendix E · Local root updates

Newton iteration uses x_next = x − f(x)/f′(x). On f(x)=x²−2, starting at 1 produces 1.5, then about 1.4167. Check the residual as well as the step size. Near a flat derivative, or when an update would leave a parameter’s physical domain, use a safeguarded step or a bracketed method.
