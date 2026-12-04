#!/usr/bin/env python3
"""Validate unique package obligations; never claim native agent or live readiness."""
from pathlib import Path
from urllib.parse import unquote,urlsplit
import hashlib,json,re,sys

ROOT=Path(__file__).resolve().parents[1]
MODULES=('core','lens','labs','store','tour','dev','ui','ux','spatial','qa','impact','ops')

def audit(root):
    root=Path(root).resolve();checks={};graph={}
    def check(key,ok,detail=''):
        if key in checks:raise ValueError('Duplicate check identity: '+key)
        checks[key]={'check':key,'status':'PASS' if ok else 'FAIL','detail':detail}
    def text(name):
        p=root/name
        return p.read_text(encoding='utf-8') if p.is_file() else ''
    skill=text('SKILL.md');front=re.match(r'^---\n(.*?)\n---\n',skill,re.S)
    desc=re.search(r'^description:\s*(.+)$',front.group(1),re.M) if front else None
    raw_description=desc.group(1).strip() if desc else ''
    try:description=json.loads(raw_description)
    except ValueError:description=''
    check('router:frontmatter',bool(front and re.search(r'^name: teraphy-seeds$',front.group(1),re.M) and isinstance(description,str) and description),'portable router requires double-quoted JSON-compatible YAML description')
    if not isinstance(description,str):description=''
    check('hermes:description-budget',0<len(description)<=60,str(len(description)))
    check('hermes:description-trigger',description.startswith('Use for Teraphy') and description.endswith('.'))
    check('router:version','2.3.0-rc.7' in skill and 'v2.0.0' in skill)
    rows=re.findall(r'^\| \[Seed\.([^]]+)\]',skill,re.M)
    check('router:exact-twelve-modules',len(rows)==12 and {s.lower() for s in rows}==set(MODULES))
    for module in MODULES:
        name='references/'+module+'.md';content=text(name)
        check('module:'+module,bool(content))
        for h in ('Inputs','Procedure','Outputs and acceptance','Handoff'):
            check('module:'+module+':'+h,'## '+h in content)
    for path in sorted(root.rglob('*.md')):
        rel=path.relative_to(root).as_posix();graph[rel]=set()
        targets=set(re.findall(r'\[[^\]]*\]\(([^)]+)\)',path.read_text(encoding='utf-8')))
        for target in sorted(targets):
            parts=urlsplit(target)
            if parts.scheme or parts.netloc:
                check('link:'+rel+':'+target,parts.scheme in ('https','http','mailto'),'external target syntax only; not fetched')
                continue
            dest=(path.parent/unquote(parts.path)).resolve() if parts.path else path
            inside=dest==root or root in dest.parents
            ok=inside and dest.is_file()
            check('link:'+rel+':'+target,ok,'local target exists within package')
            if ok and dest.suffix=='.md':graph[rel].add(dest.relative_to(root).as_posix())
            if ok and parts.fragment:
                headings=re.findall(r'^#{1,6}\s+(.+)$',dest.read_text(encoding='utf-8'),re.M)
                anchors={re.sub(r'[^\w\- ]','',h.lower()).replace(' ','-') for h in headings}
                check('anchor:'+rel+':'+target,unquote(parts.fragment) in anchors)
    seen=set();pending=['SKILL.md']
    while pending:
        node=pending.pop()
        if node in seen:continue
        seen.add(node);pending.extend(graph.get(node,set())-seen)
    for rel in sorted(graph):check('reachable:'+rel,rel in seen)
    try:
        manifest=json.loads(text('portability.json'));archive_map=manifest['archives']
        check('portability:classification',manifest['version']=='2.3.0-rc.7' and len(archive_map)==2)
        for name,entry in archive_map.items():
            p=(root/name).resolve();inside=root in p.parents
            check('archive:'+name,inside and p.is_file() and hashlib.sha256(p.read_bytes()).hexdigest()==entry['sha256'])
        for name,source in manifest['portable_copies'].items():
            check('portable-copy:'+name,bool(text(name)) and source in archive_map)
            portable=re.sub(r'^> Portable reading copy,.*\n\n','',text(name),count=1,flags=re.M)
            strip_links=lambda s:re.sub(r'\[([^\]]*)\]\([^)]+\)',r'\1',s).strip()
            check('portable-copy:'+name+':source-text',strip_links(portable)==strip_links(text(source)),'original wording preserved; link targets adapted')
    except (ValueError,KeyError,TypeError):check('portability:parse-error',False,'invalid or missing manifest')
    engineering=text('references/canonical-engineering.md')
    check('engineering:ordered-gates',re.findall(r'\*\*G([0-7]) —',engineering)==list('01234567'))
    check('archives:present',bool(text('archives/engineering-v1-source.txt')) and bool(text('archives/seeds-v2-source.txt')))
    check('runtime:contract-present',bool(text('references/runtime-contract.md')))
    for host in ('openai','claude','hermes'):
        name='references/'+host+'-runtime.md'
        check('runtime:adapter:'+host,bool(text(name)) and name in seen)
        check('runtime:adapter:'+host+':shared-contract','[shared runtime contract](runtime-contract.md)' in text(name))
        for heading in ('Selection and scope','Load and discover','Execute and persist','Acceptance'):
            check('runtime:adapter:'+host+':'+heading,'## '+heading in text(name))
    try:
        runtime_manifest=json.loads(text('portability.json'))
        check('runtime:adapter-map',runtime_manifest['adapters']=={host:'references/'+host+'-runtime.md' for host in ('openai','claude','hermes')})
        check('runtime:shared-map',runtime_manifest['runtime_contract']=='references/runtime-contract.md')
    except (ValueError,KeyError,TypeError):check('runtime:adapter-map',False,'invalid adapter manifest')
    check('runtime:handoff-contract','## Portable handoff fields' in text('references/run-contract.md') and '[run contract](run-contract.md)' in text('references/runtime-contract.md'))
    items=list(checks.values());passed=sum(x['status']=='PASS' for x in items)
    return {'kind':'unique static package obligations only','version':'2.3.0-rc.7','passed':passed,'total':len(items),'unique_check_ids':len(checks),'checks':items,'native_hermes_registration':'NOT RUN','native_hermes_agent_execution':'NOT RUN','comparative_benchmark':'NOT RUN','live_platform':'NOT RUN'}

if __name__=='__main__':
    result=audit(ROOT);print(json.dumps(result,indent=2));sys.exit(0 if result['passed']==result['total'] else 1)
