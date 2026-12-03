import os
import sys
import time

import pytest

sys.path.insert(0, os.path.dirname(os.path.dirname(__file__)))
import gapura  # noqa: E402

BUKTI = os.environ.get("BUKTI_DIR", "/bukti")


@pytest.fixture(scope="session")
def soc():
    """Analyst session on Ruang Kendali (also proves konsol is behind the gateway)."""
    return gapura.konsol("anggit")


@pytest.fixture
def evidence():
    """Append a text block to bukti/log/<name>."""
    def write(name: str, text: str):
        d = os.path.join(BUKTI, "log")
        os.makedirs(d, exist_ok=True)
        with open(os.path.join(d, name), "a", encoding="utf-8") as f:
            f.write(f"# {time.strftime('%Y-%m-%d %H:%M:%S', time.gmtime(time.time() + 7 * 3600))} WIB\n{text.rstrip()}\n\n")
    return write


def trace_events(soc, resp, timeout=15):
    """Events produced by one gateway request (by x-gapura-trace)."""
    trace = resp.headers.get("x-gapura-trace")
    assert trace, "gateway tidak mengembalikan x-gapura-trace"
    evs = gapura.wait_events(soc, lambda e: e.get("class") == "authorization", timeout=timeout, trace=trace)
    assert evs, f"event untuk trace {trace} tidak sampai ke console-api"
    return evs[0]
