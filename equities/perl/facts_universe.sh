#!/bin/zsh
# facts_universe.sh: the generic XBRL-facts readers for every company in
# src/universe.txt. Each company's facts (data.sec.gov's companyfacts API)
# into EDGAR_CACHE (by default ~/optimates's), CIK/companyfacts.json,
# fetched where missing (REFRESH=1: all again), a temporary file renamed
# into place, paced under the SEC's ten requests a second with
# EDGAR_CONTACT ("Name email") as the User-Agent it asks for; then
# perl/interest_rs.pl, revenue_rs.pl and maturities_rs.pl over them all,
# into src/sources/{interest,revenue,maturities}_filed.rs. A company that
# files no facts (or none in USD) simply has no rows.
#
#     EDGAR_CONTACT='Name email' perl/facts_universe.sh
set -e
cd ${0:A:h}/..
cache=${EDGAR_CACHE:-$HOME/optimates/data/edgar/cache}
pairs=()
while IFS=$'\t' read -r ticker cik; do
  [[ -z $ticker || $ticker == \#* ]] && continue
  pairs+=("$ticker=$cik")
  dest=$cache/$cik/companyfacts.json
  [[ -s $dest && -z ${REFRESH:-} ]] && continue
  [[ -n $EDGAR_CONTACT ]] || { echo "EDGAR_CONTACT unset, and $ticker's facts aren't cached" >&2; exit 1 }
  mkdir -p $cache/$cik
  sleep 0.15
  if curl -s -f -H "User-Agent: $EDGAR_CONTACT" -o $dest.tmp.$$ "https://data.sec.gov/api/xbrl/companyfacts/CIK$(printf %010d $cik).json"; then
    mv $dest.tmp.$$ $dest
  else
    rm -f $dest.tmp.$$; echo "$ticker ($cik): no company facts" >&2
  fi
done < src/universe.txt
for reader in interest revenue maturities; do
  perl perl/${reader}_rs.pl $pairs > src/sources/${reader}_filed.rs.tmp && mv src/sources/${reader}_filed.rs.tmp src/sources/${reader}_filed.rs
done
echo "${#pairs} companies"
