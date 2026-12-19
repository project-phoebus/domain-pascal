{ Execution test (codegen-patterns 5.2; bead domain-pascal-7c6g):
  --signed-index-products in the routines that use it, with negative and
  positive indexes, a constant part, and the same index in a listed and an
  unlisted routine.

  dpc: --signed-index-products=SPX_$STORE,SPX_$LOAD
  call: SPX_$STORE w:-3 l:100000
  call: SPX_$STORE w:40 l:7
  call: SPX_$STORE w:0 l:-9
  call: SPX_$LOAD w:-3
  call: SPX_$LOAD w:40
  call: SPX_$LOAD w:0
  call: SPX_$PLAIN w:-3
  call: SPX_$PLAIN w:40
  expect:
    mark -3
    mark 77
    mark 10000
    mark 40
    mark 77
    mark 0
    mark 0
    mark 77
    mark 0
    mark -3
    mark 77
    mark 1
    mark 40
    mark 77
    mark 8
}
module signed_products;
%include 'exec.ins.pas';
type
  ent_t = record a, b: integer; pad: array[1..110] of integer; c: integer32; end;
var
  before: array[1..4] of integer32;
  ents: array[-5..60] of ent_t;
  after: array[1..4] of integer32;

procedure spx_$store(i: integer; v: integer32); options(val_param);
begin
  ents[i].a := i;
  ents[i].c := v;
  ents[i + 1].b := 77;
  ents[i].c := ents[i].c + 1;
end;

procedure spx_$load(i: integer); options(val_param);
var k: integer; s: integer32;
begin
  k := i;
  s := ents[k].c;
  exec_$mark(ents[k].a);
  k := k + 1;
  exec_$mark(ents[k].b);
  exec_$mark(s div 10);
end;

procedure spx_$plain(i: integer); options(val_param);
begin
  exec_$mark(ents[i].a);
  exec_$mark(ents[i + 1].b);
  exec_$mark(ents[i].c mod 1000);
end;
