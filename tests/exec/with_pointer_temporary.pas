{ `with p^` under --with-pointer-slots: the record is the one p pointed
  to when the statement began (ref "With", p. 4-212: "evaluated only
  once"), whatever becomes of p in the body, and p itself still reads as p
  there (codegen-patterns 5.2, "`with`"; bead domain-pascal-w5vq):

  - plain: p never changed, read and passed in the body, across calls and
    before an `if`;
  - step: p assigned in the body;
  - swapped: p passed to a `var` parameter in the body;
  - nested: p changed by a nested routine;
  - twice: two `with`s over the same pointer, one in the other, and the
    pointer read after both;
  - param: a value parameter, its one use the `with`, one used again
    after it, and one that a callee changes through its address in it;
  - field: a pointer field of one `with`'s record that the next one opens,
    named again in the body, alone and past a call (bead
    domain-pascal-w3jw);
  - field_set, record_set, field_passed: the same with the field, or the
    record it is in, changed in the body, through another name or by a
    callee given the field;
  - loop: the statement in a loop that steps p between passes.

  dpc: --with-pointer-slots
  call: run
  expect:
  1
  1
  105
  2
  105
  3
  205
  3
  206
  3
  207
  3
  3
  208
  208
  2
  2
  2
  2
  30
  3
  2
  2
  3
  2
  3
  2
  1
  2
  3
}
module with_pointer_temporary;
%include 'exec.ins.pas';
define run;
type
  p_t = ^r_t;
  r_t = record
    n: integer32;
    v: integer32;
    ok: boolean;
    next: p_t;
  end;

procedure show(p: p_t); internal;
begin
  exec_$log_l(p^.n);
end;

procedure advance(var p: p_t); internal;
begin
  p := p^.next;
end;

procedure plain(first: p_t; flag: boolean); internal;
var
  p: p_t;
begin
  p := first;
  if p = nil then return;
  with p^ do begin
    show(p);
    if flag then v := v + 100 else v := 0;
    exec_$log_l(n);
    exec_$log_l(p^.v);
  end;
end;

procedure step(first: p_t); internal;
var
  p: p_t;
begin
  p := first;
  with p^ do begin
    p := next;
    exec_$log_l(p^.n);
    exec_$log_l(v);
  end;
end;

procedure swapped(first: p_t); internal;
var
  p: p_t;
begin
  p := first^.next;
  with p^ do begin
    v := 205;
    advance(p);
    exec_$log_l(p^.n);
    exec_$log_l(v);
  end;
end;

procedure nested(first: p_t); internal;
var
  p: p_t;

  procedure inner;
  begin
    p := p^.next;
  end;

begin
  p := first^.next;
  with p^ do begin
    inner;
    v := v + 1;
    exec_$log_l(p^.n);
    exec_$log_l(v);
  end;
end;

procedure twice(first: p_t); internal;
var
  p: p_t;
begin
  p := first^.next;
  with p^ do begin
    v := v + 1;
    with next^ do exec_$log_l(n);
    with p^ do exec_$log_l(v);
  end;
  show(p^.next);
end;

procedure param_once(p: p_t; var x: integer32); internal;
begin
  x := 0;
  with p^ do begin
    x := n;
    ok := true;
  end;
end;

procedure param_again(p: p_t; var x: integer32); internal;
begin
  x := 0;
  with p^ do begin
    v := v + 1;
    x := v;
  end;
  exec_$log_l(p^.v);
end;

procedure param_changed(p: p_t); internal;
begin
  with p^ do begin
    exec_$log_l(n);
    advance(p);
    exec_$log_l(n);
  end;
end;

procedure field(p: p_t); internal;
begin
  with p^: r, r.next^: s do begin
    exec_$log_l(r.next^.n);
    show(r.next);
    s.v := 30;
    exec_$log_l(r.next^.v);
  end;
end;

procedure field_set(p: p_t); internal;
var
  q: p_t;
begin
  q := p;
  with p^: r, r.next^: s do begin
    q^.next := s.next;
    exec_$log_l(r.next^.n);
    exec_$log_l(s.n);
    r.next := addr(s);
    exec_$log_l(r.next^.n);
  end;
end;

procedure record_set(p: p_t); internal;
var
  keep: r_t;
begin
  keep := p^;
  with p^: r, r.next^: s do begin
    p^ := s;
    exec_$log_l(r.next^.n);
    exec_$log_l(s.n);
  end;
  p^ := keep;
end;

procedure field_passed(p: p_t); internal;
var
  keep: p_t;
begin
  keep := p^.next;
  with p^: r, r.next^: s do begin
    advance(r.next);
    exec_$log_l(r.next^.n);
    exec_$log_l(s.n);
  end;
  p^.next := keep;
end;

procedure loop(first: p_t); internal;
var
  p: p_t;
begin
  p := first;
  while p <> nil do begin
    with p^ do exec_$log_l(n);
    p := p^.next;
  end;
end;

procedure run;
var
  a, b, c: r_t;
  x: integer32;
begin
  a.n := 1; a.v := 5; a.next := addr(b);
  b.n := 2; b.v := 0; b.next := addr(c);
  c.n := 3; c.v := 0; c.next := nil;
  plain(addr(a), true);
  step(addr(a));
  swapped(addr(a));
  nested(addr(a));
  twice(addr(a));
  param_once(addr(c), x);
  exec_$log_l(x);
  param_again(addr(b), x);
  exec_$log_l(x);
  param_changed(addr(b));
  field(addr(a));
  field_set(addr(a));
  record_set(addr(a));
  field_passed(addr(a));
  loop(addr(a));
end;
