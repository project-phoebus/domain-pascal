{ Golden: `--program-forms' (codegen-patterns 4, "Main programs"): a module
  unit of an SR10.2 /com program takes the program routines' forms, here
  a plain `and' of comparisons as jumping code (/com/siotf convert
  0x8368), where a kernel module forms the value with Scc. }
module pf;
var c: char; x: integer;
procedure p;
begin
  if (c >= '0') and (c <= '9') then x := 1;
end;
