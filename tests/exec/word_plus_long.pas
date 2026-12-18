{ Execution test (/lib/gprlib gap 141, bead domain-pascal-qx0e): a word
  updated by a longword variable, `w := w + l`: the longword's low word is
  added into the word, for a sum past the longword's word and a difference,
  and the value with the word second or the longword an expression.

  call: WP_$RUN
  expect:
    105
    4
    95
    6
    104
}
module word_plus_long;
%include 'exec.ins.pas';

procedure step(in out w: integer; l: integer32);
begin
  w := w + l;
end;

procedure back(in out w: integer; l: integer32);
begin
  w := w - l;
end;

procedure other(in out w: integer; l: integer32);
begin
  w := l + w;
end;

procedure expr(in out w: integer; in l: integer32);
begin
  w := w + (l - 1);
end;

procedure wp_$run;
var
  w: integer;
begin
  w := 100;
  step(w, 5);
  exec_$log_w(w);
  w := -1;
  step(w, 16#10005);
  exec_$log_w(w);
  w := 100;
  back(w, 16#30005);
  exec_$log_w(w);
  w := 1;
  other(w, 16#20005);
  exec_$log_w(w);
  w := 100;
  expr(w, 5);
  exec_$log_w(w);
end;
