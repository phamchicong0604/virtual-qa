"""Check documentation coverage and synthetic input independently of Rust."""
import csv
import json
import re
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
import sys

root = Path(__file__).resolve().parents[1]
docs = list(root.glob("*.md")) + list((root / "docs").glob("*.md"))
for file in docs:
    content = file.read_text(encoding="utf8")
    for dest in re.findall(r"\]\(([^)]+)\)", content):
        assert (file.parent / dest).is_file(), (file, dest)
    for snippet in re.findall(r"```json\n(.*?)```", content, re.S):
        json.loads(snippet)

def read(path):
    return (root / path).read_text(encoding="utf8")

backlog = read("BACKLOG.md")
for path, pattern in [
    ("docs/02-srs.md", r"\bN?FR-\d+"),
    ("docs/05-quality-ops.md", r"\bAT-\d+"),
]:
    ids = set(re.findall(pattern, read(path)))
    assert ids and ids == set(re.findall(pattern, backlog)), path
    print(path, len(ids), "IDs covered")

epics = re.findall(r"^## E(\d+)", backlog, re.M)
assert len(set(epics)) == len(epics) == 10
stories = re.findall(r"^### US-([\d.]+)", backlog, re.M)
tasks = re.findall(r"\[ \] T-([\d.]+)", backlog)
subs = re.findall(r"\[ \] ST-([\d.]+)", backlog)
for parents, children in [(epics, stories), (stories, tasks), (tasks, subs)]:
    assert len(set(children)) == len(children)
    assert {s.rsplit(".", 1)[0] for s in children} == set(parents)
assert len(stories) == 16 and len(tasks) == 32 and len(subs) == 64
for story in backlog.split("### US-")[1:]:
    assert re.search(r"N?FR-\d+", story) and re.search(r"AT-\d+", story)
print("Hierarchy:", *map(len, (epics, stories, tasks, subs)))
rows = list(csv.DictReader(read("examples/knowledge.tsv").splitlines(), delimiter="\t"))
assert all(len(row) == 8 and all(row.values()) for row in rows)
for project, release, expected in [("DEMO_A","r1",{"R1","S1"}),("DEMO_A","r2",set()),("DEMO_B","r1",{"C1"})]:
    selected = {r["id"] for r in rows if (r["project"], r["release"], r["status"]) == (project, release, "active")}
    assert selected == expected
print("Links, JSON examples and fixture checks passed")
import sqlite3
assert len(docs) == 26
for doc in docs:
    if doc.name != 'README.md':
        assert str(doc.relative_to(root)) in read('README.md')
matrix = read('docs/23-traceability.md')
records = [line for line in matrix.splitlines() if line.startswith('| E') and not line.startswith('| Epic')]
assert len(records) == len(stories)
for story, record in zip(backlog.split("### US-")[1:], records):
    uid = story.split()[0]
    req, at = re.search(r'Truy vết\*\* · (.+) → (AT-\d+)', story).groups()
    assert f'| E{uid[:2]} | US-{uid} | {req} |' in record
    assert f'| {at} |' in record
    assert re.search(r'\]\((.+?\.md)\)', record).group(1) in story
    assert len(re.findall(r'\[ \] T-' + re.escape(uid) + r'\.\d+', story)) == 2
    for task in tasks:
        if task.startswith(uid + '.'):
            assert len([sub for sub in subs if sub.startswith(task + '.')]) == 2
print('26 documents and all traceability rows checked')
api = json.loads(read('contracts/openapi.json'))
ops = set()
for path, methods in api['paths'].items():
    assert path.startswith('/v1/projects/{project}/')
    for method, op in methods.items():
        assert set(re.findall(r'{(.*?)}', path)) == {p['name'] for p in op['parameters'] if p['in'] == 'path'}
        assert op['operationId'] not in ops
        ops.add(op['operationId'])
        assert 'default' in op['responses']
        assert any(code.startswith('2') for code in op['responses'])
        if path.endswith('/runs'):
            assert any(p['name'] == 'Idempotency-Key' and p['required'] for p in op['parameters'])
assert len(ops) == 13
print('OpenAPI path, operation and response checks passed')
db = sqlite3.connect(':memory:')
db.executescript(read('contracts/schema.sql'))
def reject(sql):
    try:
        db.execute(sql)
    except sqlite3.IntegrityError:
        return
    raise AssertionError(sql)
db.executescript("""
INSERT INTO project(project_id) VALUES ('DEMO_A'), ('DEMO_B');
INSERT INTO document VALUES ('DEMO_A','d',1,'digest','fixture');
INSERT INTO node VALUES ('DEMO_A','n',1,'d',1,'s','rule','example','r1','reviewer','active');
INSERT INTO plan VALUES ('DEMO_A','p',1,'hash','[]','[]');
INSERT INTO run VALUES ('DEMO_A','r','p',1,'img','queued','deadline','a','key','hash');
INSERT INTO event VALUES ('DEMO_A','r',1,'t','queued','{}');
""")
reject("INSERT INTO node VALUES ('DEMO_B','n',1,'d',1,'s','rule','example','r1','reviewer','active')")
reject("INSERT INTO node VALUES ('DEMO_A','m',1,'d',1,'s','rule','example','r1',NULL,'active')")
reject("INSERT INTO run VALUES ('DEMO_A','r2','p',1,'img','queued','deadline','a','key','hash')")
reject("INSERT INTO proposal VALUES ('DEMO_A','id',1,'diff','ref','me','me','approved')")
reject("INSERT INTO event VALUES ('DEMO_B','r',1,'t','queued','{}')")
assert not db.execute('PRAGMA foreign_key_check').fetchall()
assert db.execute('PRAGMA integrity_check').fetchone()[0] == 'ok'
db.close()
print('SQLite creation and five rejection checks passed')

if "--zip" in sys.argv:
    files = [root / "README.md", root / "BACKLOG.md", root / "AGENTS.md"] + [root / "docs" / name for name in ['01-product.md', '02-srs.md', '03-architecture.md', '04-contracts.md', '05-quality-ops.md', '06-brd.md', '07-hld.md', '08-lld.md', '09-database.md', '10-api.md', '11-brain.md', '12-router.md', '13-knowledge.md', '14-learning.md', '15-skills.md', '16-memory.md', '17-vm.md', '18-security.md', '19-ux.md', '20-rust.md', '21-devops.md', '22-performance.md', '23-traceability.md']] + [root / p for p in ("contracts/openapi.json", "contracts/schema.sql", "Cargo.toml", ".gitignore", "src/main.rs", "tests/router.rs",
        "examples/knowledge.tsv", ".github/workflows/check.yml", "tools/check.py")]
    target = root.parent / "virtual-qa.zip"
    assert set(docs).issubset(files)
    for file in files:
        assert file.resolve() == file.absolute()
    with ZipFile(target, "w", ZIP_DEFLATED) as archive:
        for file in sorted(files):
            archive.write(file, "virtual-qa/" + file.relative_to(root).as_posix())
    with ZipFile(target) as archive:
        assert archive.testzip() is None
        assert len(archive.namelist()) == len(files)
        for file in files:
            assert archive.read("virtual-qa/" + file.relative_to(root).as_posix()) == file.read_bytes()
    print("Verified", len(files), "archived files")
