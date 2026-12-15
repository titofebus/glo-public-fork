"""Regression probes for the Glo desktop UI source rules."""

from pathlib import Path
import runpy
import tempfile
import unittest


rules = runpy.run_path(str(Path(__file__).with_name("check-glo-ui.py")))
source_findings = rules["source_findings"]
glyph_findings = rules["glyph_findings"]


class DesignRules(unittest.TestCase):
    def test_reports_bypasses_in_a_pane(self):
        source = (
            "rune_theme_opencode::kit(false)\n"
            "Color::srgb(\n    0x123456)\n"
            'Icon { name: "local", view: 24.0 }\n'
            'Segmented::new("local")\n'
            "el().radius(8.0)\n"
            'include_bytes!("../../assets/gloam/mascots/fox.png");\n'
            "Color::srgba_u8(255, 0, 0, 255)\n"
        )
        findings = source_findings("src/rune_ui/meetings.rs", source)
        self.assertEqual([int(line.split(":")[1]) for line in findings], [1, 2, 4, 5, 6, 7, 8])

    def test_allows_shared_roles_and_ignores_example_prose(self):
        source = '''
            // Color::srgb(0x123456)
            let example = r#"Segmented::new("local"); el().radius(8.0)"#;
            Color::srgb(super::glo_theme::WHITE);
            el().radius(p.k.radius.lg);
            rune_theme_opencode::FONTS;
        '''
        self.assertEqual(source_findings("src/rune_ui/meetings.rs", source), [])
        self.assertEqual(source_findings(rules["THEME"], "Color::srgb(0x123456)"), [])
        self.assertEqual(source_findings(rules["SEGMENTS"], 'Segmented::new("")'), [])

    def test_glyphs_use_theme_ink_and_are_registered_once(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            catalog = root / rules["ICONS"]
            catalog.parent.mkdir(parents=True)
            catalog.write_text('glyph!(SEARCH, "search");', encoding="utf-8")
            icon = root / "assets/gloam/icons/search.svg"
            icon.parent.mkdir(parents=True)
            icon.write_text('<path fill="currentColor" />', encoding="utf-8")
            self.assertEqual(glyph_findings(root), [])
            icon.write_text("<path stroke='#e60000' />", encoding="utf-8")
            (icon.parent / "unregistered.svg").write_text("<path />", encoding="utf-8")
            findings = glyph_findings(root)
            self.assertEqual(len(findings), 2)
            self.assertIn("register unregistered.svg", findings[0])
            self.assertIn("use currentColor", findings[1])


if __name__ == "__main__":
    unittest.main()
