# Changelog

## 0.2.0

- A zero validity window no longer gives a NaN score or panics `top_k`.
- A NaN score ranks last in `top_k`.
- Very large windows no longer overflow.
- `refresh` and `record_evidence` move the clock forward to the time given.
