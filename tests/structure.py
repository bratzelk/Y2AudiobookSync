"""Exercise the same source checks as CI, including their boundaries."""
import runpy
import unittest

check = runpy.run_path("scripts/check-source.py")["check_structure"]


class StructureTests(unittest.TestCase):
    def test_file_limit(self):
        check("limit.c", "\n" * 400, {})
        with self.assertRaisesRegex(SystemExit, "exceeds 400 lines"):
            check("large.h", "\n" * 401, {})

    def test_copies(self):
        # Four tokens per statement, with distinct values to avoid internal repeats.
        statements = [f"x += {i};" for i in range(25)]
        seen = {}
        source = "\n".join(statements)
        check("first.c", source, seen)
        check("short.c", source[:-1], seen)
        with self.assertRaisesRegex(SystemExit, "second.c:2 and first.c:1"):
            check("second.c", "// copy\n" + " /* comment */ ".join(statements), seen)
        with self.assertRaisesRegex(SystemExit, "first.c:26 and first.c:1"):
            check("first.c", source + "\n" + source, {})

    def test_normalized_copies(self):
        source = 'log_value(x, y, "ready", 1.25, \'a\', true); x += y; ' * 6
        for copy in (source.replace("x", "total"),
                     source.replace("1.25", "42U").replace("true", "false"),
                     source.replace("x", "count").replace("ready", "done").replace("'a'", "'z'")):
            with self.subTest(copy=copy):
                seen = {}
                check("a.c", source, seen)
                with self.assertRaisesRegex(SystemExit, "b.c:1 and a.c:1"):
                    check("b.c", copy, seen)

    def test_different_logic(self):
        source = "send(x, y, obj.field); x += y; " * 7
        with self.assertRaisesRegex(SystemExit, "Repeated"):
            check("control.c", source + source, {})
        for other in ("send(x, y, obj.field); x += x; ",
                      "send(x, y, obj.field); x -= y; ",
                      "save(x, y, obj.field); x += y; ",
                      "send(x, y, obj.other); x += y; "):
            seen = {}
            check("a.c", source, seen)
            check("b.c", other * 7, seen)


unittest.main()
