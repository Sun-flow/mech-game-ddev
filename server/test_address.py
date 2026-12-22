"""The game's service address and the service's name agree.

The game posts feedback to `SERVICE_ADDRESS` of `crates/game/src/upload.rs`
(SPECS.md section 13.10, R18.16); the host serves the Worker at
`https://NAME.SUBDOMAIN.workers.dev`, NAME being `name` of `wrangler.toml`.
A change to one without the other would leave every build sending to an
address that nothing answers, so this test fails on it.

Run with: python3 -m unittest discover -s server -p "test_*.py"
"""

import pathlib
import re
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
UPLOAD = ROOT / "crates" / "game" / "src" / "upload.rs"
WRANGLER = ROOT / "server" / "wrangler.toml"
DEPLOY = ROOT / ".github" / "workflows" / "deploy-server.yml"


def service_address(text):
    """The value of `SERVICE_ADDRESS` in the text of `upload.rs`."""
    found = re.findall(r'^pub const SERVICE_ADDRESS: &str = "([^"]*)";$', text, re.M)
    if len(found) != 1:
        raise ValueError("SERVICE_ADDRESS is not written once as a plain text constant")
    return found[0]


def worker_name(text):
    """The top-level `name` of the text of `wrangler.toml`."""
    top = text.split("\n[", 1)[0]
    found = re.findall(r'^name = "([^"]*)"$', top, re.M)
    if len(found) != 1:
        raise ValueError("wrangler.toml has no single top-level name")
    return found[0]


def agree(address, name):
    """Whether the address is empty or is the Worker's on workers.dev."""
    if address == "":
        return True
    return re.fullmatch(
        r"https://" + re.escape(name) + r"\.[a-z0-9]([a-z0-9-]*[a-z0-9])?\.workers\.dev",
        address,
    ) is not None


class Address(unittest.TestCase):
    def test_the_rule(self):
        self.assertTrue(agree("", "mech-game-uploads"))
        self.assertTrue(agree("https://mech-game-uploads.example.workers.dev", "mech-game-uploads"))
        self.assertFalse(agree("https://other.example.workers.dev", "mech-game-uploads"))
        self.assertFalse(agree("http://mech-game-uploads.example.workers.dev", "mech-game-uploads"))
        self.assertFalse(agree("https://mech-game-uploads.example.workers.dev/", "mech-game-uploads"))
        self.assertFalse(agree("https://mech-game-uploads.example.workers.dev.evil.test", "mech-game-uploads"))

    def test_the_games_address_is_the_services(self):
        address = service_address(UPLOAD.read_text(encoding="utf-8"))
        name = worker_name(WRANGLER.read_text(encoding="utf-8"))
        self.assertTrue(
            agree(address, name),
            "SERVICE_ADDRESS %r is not https://%s.SUBDOMAIN.workers.dev: change both "
            "together, and deploy (server/README.md)" % (address, name),
        )

    def test_the_deploy_checks_the_games_address(self):
        # The deploy workflow reads the address from upload.rs itself, so a
        # renamed constant must not leave it checking nothing.
        if DEPLOY.exists():
            self.assertIn("SERVICE_ADDRESS", DEPLOY.read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
