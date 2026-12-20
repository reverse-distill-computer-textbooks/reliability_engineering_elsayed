# Appendix B · Reliability of runs of consecutive failures

Track the current terminal run of failed components until the run reaches k; that state is absorbing. For independent positions with failure probability pᵢ, a success resets the run to zero and a failure increments it. Three positions with k=2 fail when positions 1–2 or 2–3 both fail, giving 2p²−p³ for identical independent positions. Confirm linear versus circular adjacency before applying this result.
