{ Frames by size class (--size-class-frames; codegen-patterns 2, "Frame
  layout"; bead domain-pascal-g1jug): longwords, words, bytes, whatever
  the declaration order; in each class the locals in reverse declaration
  order, then the value parameters' copies, last parameter first.
  VOLX_$MOUNT has the word local at -50, the word copies at -52 to -58,
  the boolean local at -60 and the boolean copies at -62 and -64. }
module size_class_frames;

procedure use(var b: boolean; var w: integer; var l: integer32); extern;

procedure p(dev: integer; force: boolean; bus: integer);
var
  b: boolean;
  w: integer;
  l: integer32;
begin
  use(b, w, l);
  use(force, dev, l);
  use(b, bus, l);
end;
