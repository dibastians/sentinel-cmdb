"""Uji API dari ujung ke ujung. Jalankan backend dengan SEED_DEMO_DATA=true di database kosong.
SEED_DEMO_PASSWORD harus sama untuk backend dan tes ini.
Alamat lain: python3 scripts/uji_api.py http://localhost:8080/api"""

import json, os, re, sys, urllib.error, urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
B = sys.argv[1] if len(sys.argv) > 1 else "http://localhost:8080/api"


def c(m, p, b=None, t=None, raw=False):
    d = (
        b.encode()
        if raw and b is not None
        else (json.dumps(b).encode() if b is not None else None)
    )
    r = urllib.request.Request(
        B + p,
        d,
        {
            "Content-Type": "text/csv" if raw else "application/json",
            **({"Authorization": "Bearer " + t} if t else {}),
        },
        method=m,
    )
    try:
        x = urllib.request.urlopen(r)
        s, o = x.status, x.read().decode()
    except urllib.error.HTTPError as e:
        s, o = e.code, e.read().decode()
    try:
        o = json.loads(o)
    except ValueError:
        pass
    return s, o


def login(e, p):
    s, o = c("POST", "/auth/login", {"email": e, "password": p})
    assert s == 200, (e, s, o)
    return o["token"]


seed = open(ROOT / "backend/src/seed.rs").read()
em = re.findall(r"'([\w.]+@cmdb\.local)', '", seed)
pw = os.environ["SEED_DEMO_PASSWORD"]
A, E, V = [login(e, pw) for e in em[:3]]
gagal = 0


def ok(name, got, want):
    global gagal
    gagal += got != want
    print(
        "OK " if got == want else "BEDA",
        name,
        got,
        "" if got == want else f"(harusnya {want})",
    )


ok("tanpa token", c("GET", "/cis")[0], 401)
ok("login salah", c("POST", "/auth/login", {"email": em[0], "password": "x"})[0], 401)
for p in (
    "/auth/me",
    "/dashboard/summary",
    "/users",
    "/cis",
    "/relationships",
    "/changes",
    "/audit-logs",
    "/export/cis.csv",
):
    ok("GET " + p, c("GET", p, t=A)[0], 200)
ok("viewer users", c("GET", "/users", t=V)[0], 403)
ci = dict(ci_code="uji-1", name="Uji", ci_type="server", owner_name="Tim")
ok("viewer buat CI", c("POST", "/cis", ci, V)[0], 403)
s, x = c("POST", "/cis", ci, E)
ok("editor buat CI", s, 201)
i = x["id"]
ok("duplikat", c("POST", "/cis", ci, E)[0], 409)
ok("tipe salah", c("POST", "/cis", {**ci, "ci_code": "z", "ci_type": "xx"}, E)[0], 400)
ok("ubah", c("PUT", "/cis/" + i, {**ci, "name": "Uji 2"}, E)[0], 200)
ok("riwayat", len(c("GET", f"/cis/{i}/history", t=V)[1]), 2)
y = c("GET", "/cis", t=A)[1]
o = [k for k in y if k["id"] != i][0]
s, r = c(
    "POST",
    "/relationships",
    dict(source_ci_id=i, target_ci_id=o["id"], relationship_type="depends_on"),
    E,
)
ok("relasi", s, 201)
ok(
    "dampak",
    any(
        k["ci_code"] == "UJI-1" and k["direction"] == "downstream"
        for k in c("GET", f"/cis/{o['id']}/impact", t=V)[1]
    ),
    True,
)
ok("hapus relasi", c("DELETE", "/relationships/" + r["id"], t=E)[0], 204)
rf = lambda t: c(
    "POST",
    "/changes",
    dict(title="RFC uji", change_type="normal", risk_level="low", ci_ids=[i]),
    t,
)
st = lambda id, s, t: c("PATCH", f"/changes/{id}/status", {"status": s}, t)[0]
s, q = rf(E)
ok("buat RFC", s, 201)
print("   status awal", q["status"], q["affected_cis"])
ok("editor setujui", st(q["id"], "approved", E), 403)
ok("editor langsung completed tanpa persetujuan", st(q["id"], "completed", E), 400)
s, q = rf(A)
ok("admin setujui RFC sendiri", st(q["id"], "approved", A), 403)
s, q = rf(E)
ok("admin setujui RFC orang", st(q["id"], "approved", A), 200)
ok("editor mulai", st(q["id"], "in_progress", E), 200)
ok("editor selesai", st(q["id"], "completed", E), 200)
csv = "ci_code,name,ci_type,status,owner_name,vendor,ip_address,confidentiality\nUJI-1,Uji CSV,server,active,Tim,Dell,10.9.9.9,critical\n"
s, q = c("POST", "/import/cis.csv", csv, E, True)
print("   impor", s, q)
z = c("GET", "/cis/" + i, t=A)[1]
ok(
    "impor memperbarui kolom",
    (z["name"], z["vendor"], z["ip_address"], z["confidentiality"]),
    ("Uji CSV", "Dell", "10.9.9.9", "critical"),
)
ok(
    "impor tercatat di riwayat",
    c("GET", f"/cis/{i}/history", t=V)[1][0]["change_type"],
    "imported",
)
z = dict(z)
s, q = c(
    "POST",
    "/import/cis.csv",
    "ci_code,name,ci_type,owner_name\nUJI-1,Uji CSV,server,Tim\n",
    E,
    True,
)
ok(
    "kolom yang tidak ada di CSV tidak menimpa",
    c("GET", "/cis/" + i, t=A)[1]["confidentiality"],
    "critical",
)
s, ex = c("GET", "/export/cis.csv", t=A)
s, q = c("POST", "/import/cis.csv", ex, A, True)
ok("ekspor lalu impor lagi", (s, q["failed"]), (200, []))
ok("viewer hapus", c("DELETE", "/cis/" + i, t=V)[0], 403)
ok("hapus CI", c("DELETE", "/cis/" + i, t=A)[0], 204)
print(f"\n{gagal} gagal")
sys.exit(1 if gagal else 0)
