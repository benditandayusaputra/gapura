"""S11 Image tanpa tanda tangan: `just pasang` menjalankan cosign verify sebelum mengganti container.
Tes ini memeriksa jejaknya di event (dicatat oleh just pasang); demo dijalankan dengan scripts/s11.sh."""
import gapura

S = "S11"


def test_s11_unsigned_image_refused(soc):
    rej = gapura.events(soc, scenario=S, activity="image_rejected", limit=20)
    ok = gapura.events(soc, scenario=S, activity="image_accepted", limit=20)
    assert rej, "belum ada penolakan image tercatat: jalankan scripts/s11.sh (just pasang svc-order:disusupi)"
    assert "cosign verify gagal" in rej[0]["detail"]
    assert ok, "image bertanda tangan pipeline seharusnya diterima"
