#!/bin/zsh
# fetch_gm_deliveries.sh [SINCE_YEAR]: GM's U.S. deliveries by model, each
# quarter's table (a PDF its quarterly sales release links, "GM-Deliveries-
# Q3-2026.pdf" or the like) into GM_CACHE (by default
# ~/optimates/data/gm/cache), named GM-Deliveries-Q<q>-<yyyy>.pdf by the
# quarter its first line states ("GM U.S. DELIVERIES FOR QUARTER 3 2026").
# The releases are found from the newsroom's sitemap (robots.txt names it):
# every Pages/news/us/en/<year>/ page with "sales" in its name, from
# SINCE_YEAR (2024 by default); each page's PDF links with "Deliver" in
# their names. What's there kept. Paced at the newsroom's robots.txt
# crawl-delay, ten seconds. The PDFs are served from pressroom.gm.com
# (news.gm.com's own download path answers 404 to a script). A refusal
# (403) stops it: no way around a refusal is tried.
dest=${GM_CACHE:-$HOME/optimates/data/gm/cache}
since=${1:-2024}
mkdir -p $dest
tmp=$(mktemp -d)
trap 'rm -rf $tmp' EXIT
get() {
  sleep 10
  local code
  code=$(curl -sL -A 'Mozilla/5.0' -o "$2" -w '%{http_code}' "$1")
  [[ $code == 403 ]] && { echo "refused (403): $1" >&2; exit 1 }
  [[ $code == 200 ]]
}
get https://news.gm.com/sitemap-gmnews.xml $tmp/sitemap.xml || { echo "no sitemap" >&2; exit 1 }
for page in $(grep -oE '<loc>[^<]*/Pages/news/us/en/[0-9]{4}/[a-z]{3}/[^<]*[Ss]ales[^<]*\.html</loc>' $tmp/sitemap.xml \
              | sed -E 's#</?loc>##g' | sort -u); do
  year=$(print -r -- $page | sed -E 's#.*/Pages/news/us/en/([0-9]{4})/.*#\1#')
  (( year < since )) && continue
  get "$page" $tmp/page.html || { echo "$page: no page" >&2; continue }
  for pdf in $(grep -oE 'href="[^"]*[Dd]eliver[^"]*\.pdf"' $tmp/page.html | sed -E 's/href="//; s/"$//; s|^https://[^/]*||' | sort -u); do
    get "https://pressroom.gm.com$pdf" $tmp/table.pdf || { echo "${pdf:t}: failed" >&2; continue }
    # Its quarter from its own first line, not its file name.
    head=$(swift ${0:A:h}/pdftext.swift $tmp/table.pdf 2>/dev/null | grep -m1 -oE 'QUARTER [1-4] [0-9]{4}')
    [[ -n $head ]] || { echo "${pdf:t}: no quarter in its heading" >&2; continue }
    q=${head#QUARTER }; q=${q%% *}; y=${head##* }
    name=GM-Deliveries-Q$q-$y.pdf
    [[ -s $dest/$name ]] && continue
    mv $tmp/table.pdf $dest/$name.part && mv $dest/$name.part $dest/$name && echo "$name (from ${pdf:t})"
  done
done
