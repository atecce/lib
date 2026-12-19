package Forms;
# The general before the particular: for each field of a company's spec,
# lib's items (Items.pm, from equities::item) whose label pattern matches
# every label the field reads in the company's filings (ReportLabels.pm):
# where one does, the field can be that item's name (a spec's item term)
# rather than a regex of the company's own. Served by glued ("forms").
use strict;
use warnings;
use Items;
use ReportLabels;
use Statement;

# (filings, [field, labels read, items matching all of them]...), in the
# spec's order; a field reading no label in the filings has none.
sub forms {
    my ($dir, $want, $spec_path) = @_;
    my ($filings, @rows) = ReportLabels::labels($dir, $want);
    my @labels = map { $_->[3] } @rows;
    my $spec = Statement::spec($spec_path);
    my @out;
    for my $f (@{$spec->{fields}}) {
        my ($name, $alternatives) = @$f;
        # Its terms' regexes, an item term's being already its item's (Statement::spec).
        my @res = map { my ($re) = split /@/, $_; my ($a) = split /\s+if\s+/, $re; $a } map { @$_ } @$alternatives;
        my @read = grep { my $l = $_; grep { my $re = $_; eval { $l =~ /$re/ } } @res } @labels;
        my @items = @read ? grep {
            my $re = $Items::LABEL{$_};
            !grep { my $l = $_; !eval { $l =~ /$re/ } } @read
        } sort keys %Items::LABEL : ();
        push @out, [$name, \@read, \@items];
    }
    return ($filings, @out);
}

1;
