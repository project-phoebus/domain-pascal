{ tests/debug-a64/square.ins.pas - %included by lines.pas, so that its
  routine's line rows name this file (docs/aarch64.md, "Debug
  information"). }
function square(n: integer32): integer32;
begin
  square := n * n;
end;
