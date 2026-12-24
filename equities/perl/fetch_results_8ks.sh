#!/bin/zsh
# fetch_results_8ks.sh CIK: the company's 8-Ks reporting results (item
# 2.02) into the EDGAR cache (EDGAR_CACHE, by default ~/optimates's), each
# 8-K's index and its 99 exhibits under <cache>/<CIK>/<accession>/, for
# specs of "form 8-K" (literals.pl): Tesla's production and deliveries.
# What's there already kept. The submissions files are the cache's own
# (edgar-documents fetches them). EDGAR_CONTACT is the User-Agent the SEC
# asks for ("Name email"). Paced under its ten requests a second. ITEMS
# and SINCE pass through to results_8ks.pl (other items: agreements,
# announcements); PRIMARY=1 fetches each 8-K's own document too (an item
# 1.01 agreement is described there, not in an exhibit).
cik=$1
[[ -n $cik && -n $EDGAR_CONTACT ]] || { echo "usage: EDGAR_CONTACT='Name email' fetch_results_8ks.sh CIK"; exit 1 }
dest=${EDGAR_CACHE:-$HOME/optimates/data/edgar/cache}/$cik
# A file whole or not at all (fetched beside it, then moved over it):
# another reader of the cache never sees half.
get() { sleep 0.15; curl -s -f -H "User-Agent: $EDGAR_CONTACT" -o "$2.tmp.$$" "$1" && mv -f "$2.tmp.$$" "$2" || { rm -f "$2.tmp.$$"; false } }
perl ${0:A:h}/results_8ks.pl $dest/submissions.json $dest/CIK*-submissions-*.json(N) | while read filed acc primary; do
  dir=$dest/${acc//-/}
  mkdir -p $dir
  base=https://www.sec.gov/Archives/edgar/data/$cik/${acc//-/}
  [[ -s $dir/index.htm ]] || get "$base/$acc-index.htm" $dir/index.htm || { echo "$acc: no index"; continue }
  [[ -n ${PRIMARY:-} && -n $primary && ! -s $dir/$primary ]] && { get "$base/$primary" $dir/$primary || echo "$acc: $primary failed" }
  # The index's rows: a document's link, then its type (EX-99.1).
  for doc in $(tr -d '\n' < $dir/index.htm | grep -o -E 'href="[^"]*/[^"/]+\.htm"[^<]*</a></td>[[:space:]]*<td[^>]*>EX-99' \
               | sed -E 's|href="[^"]*/([^"/]+\.htm)".*|\1|' | sort -u); do
    [[ -s $dir/$doc ]] || get "$base/$doc" $dir/$doc || echo "$acc: $doc failed"
  done
done
