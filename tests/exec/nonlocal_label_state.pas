{ Execution test: a label that one branch of the routine and a non-local
  `goto' of a nested routine reach keeps nothing the branch had in a
  register (docs/register-model.md F4; beads domain-pascal-f7nf8, -07mtr).

  warns: best effort (not byte-identical): a non-local `goto`
  call: NLS_$T l:5 w:0
  call: NLS_$T l:6 w:1
  call: NLS_$T l:7 w:0
  expect:
    5
    77
    mark 1
}
module nonlocal_label_state;
%include 'exec.ins.pas';

type
  r_t = record a: integer32; b: integer32; end;
  p_t = ^r_t;

var
  g, h: integer32;
  r: r_t;

procedure run(p: p_t; k: integer); options(val_param, internal);
label 9;
  procedure inner;
  begin
    p^.a := 77;
    g := 77;
    goto 9;
  end;
begin
  if p^.a = 5 then goto 9;
  if k = 1 then inner;
  exec_$mark(1);
  return;
9:
  h := p^.a;
  exec_$log_l(h);
end;

procedure nls_$t(v: integer32; k: integer); options(val_param);
begin
  r.a := v;
  g := v;
  run(addr(r), k);
end;
