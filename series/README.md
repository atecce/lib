# series

Time series, pure and general: values in time order, dated by calendar
day (`Series`: built from (day, value) pairs in any order, one value a day,
looked up on a day, at the last day on or before it, or by month). It
knows time and calendars; what the values measure and where they come from
belong to the caller. Order-free inference (correlation, least squares,
ratios) is `stats`' (`math/stats`), below it. It names no domain it may be
used in: particulars depend on it, never it on them.
