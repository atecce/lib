#!/bin/zsh
# fetch_filing.sh CIK ACCESSION...: each filing whole into the EDGAR cache
# (EDGAR_CACHE, by default ~/optimates's): its index, FilingSummary.xml and
# every R page it lists (the XBRL viewer's statements and notes), its main
# document, and its 99 exhibits (a results release, a 6-K's report). For a
# company read beyond the statements: key metrics in the main document,
# notes (debt, equity), a foreign issuer's 20-Fs and 6-Ks. What's there
# already is kept. EDGAR_CONTACT is the User-Agent the SEC asks for ("Name
# email"). Paced under its ten requests a second.
cik=$1; shift
[[ -n $cik && $# -gt 0 && -n $EDGAR_CONTACT ]] || { echo "usage: EDGAR_CONTACT='Name email' fetch_filing.sh CIK ACCESSION..."; exit 1 }
cik=$((10#$cik))
# A file whole or not at all (fetched beside it, then moved over it):
# another reader of the cache never sees half.
get() { [[ -s $2 ]] && return 0; sleep 0.15; curl -s -f -H "User-Agent: $EDGAR_CONTACT" -o "$2.tmp.$$" "$1" && mv -f "$2.tmp.$$" "$2" || { rm -f "$2.tmp.$$"; false } }
for acc in "$@"; do
  acc=${acc//-/}
  dashed=${acc[1,10]}-${acc[11,12]}-${acc[13,18]}
  dir=${EDGAR_CACHE:-$HOME/optimates/data/edgar/cache}/$cik/$acc
  base=https://www.sec.gov/Archives/edgar/data/$cik/$acc
  mkdir -p $dir
  get "$base/$dashed-index.htm" $dir/index.htm || { echo "$dashed: no index"; continue }
  # The index's documents, "file type" a line (index_docs.pl).
  rows=$(perl ${0:A:h}/index_docs.pl $dir/index.htm)
  # The main document: the first row's (the form's own type); then EX-99s.
  print -r -- $rows | head -1 | read main type
  [[ -n $main ]] && { get "$base/$main" $dir/$main || echo "$dashed: $main failed" }
  print -r -- $rows | awk '$2 ~ /^EX-99/ {print $1}' | sort -u | while read doc; do
    get "$base/$doc" $dir/$doc || echo "$dashed: $doc failed"
  done
  # The XBRL viewer's pages, where it has them.
  if get "$base/FilingSummary.xml" $dir/FilingSummary.xml; then
    for r in $(grep -o -E '<HtmlFileName>R[0-9]+\.htm</HtmlFileName>' $dir/FilingSummary.xml | sed -E 's|</?HtmlFileName>||g'); do
      get "$base/$r" $dir/$r || echo "$dashed: $r failed"
    done
  else
    rm -f $dir/FilingSummary.xml
  fi
  echo "$dashed: $(ls $dir | wc -l | tr -d ' ') files"
done
