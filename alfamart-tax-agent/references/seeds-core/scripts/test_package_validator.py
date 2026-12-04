#!/usr/bin/env python3
"""Controlled negative checks against this package, restoring exact bytes in finally."""
import json
from validate_package import ROOT,audit

def fails(relative,change,key):
    path=ROOT/relative;original=path.read_bytes()
    try:
        path.write_bytes(change(original))
        result=audit(ROOT)
        assert any(x['check']==key and x['status']=='FAIL' for x in result['checks']),key
        return {'case':key,'status':'PASS','observed':'validator rejected injected defect'}
    finally:path.write_bytes(original)

def main():
    original=audit(ROOT);assert original['passed']==original['total']
    cases=[]
    cases.append(fails('references/qa.md',lambda b:b+b'\n[missing](missing-runtime-rule.md)\n','link:references/qa.md:missing-runtime-rule.md'))
    cases.append(fails('SKILL.md',lambda b:b.replace(b'description: "Use for Teraphy work: plan, build, research and review."',b'description: "'+b'x'*61+b'"'),'hermes:description-budget'))
    cases.append(fails('archives/seeds-v2-source.txt',lambda b:b+b'changed','archive:archives/seeds-v2-source.txt'))
    cases.append(fails('references/qa.md',lambda b:b.replace(b'## Inputs',b'## Removed inputs',1),'module:qa:Inputs'))
    cases.append(fails('references/qa.md',lambda b:b+b'\n[escape](../../../outside.md)\n','link:references/qa.md:../../../outside.md'))
    cases.append(fails('portability.json',lambda b:b'{invalid','portability:parse-error'))
    cases.append(fails('SKILL.md',lambda b:b.replace(b'description: "Use for Teraphy work: plan, build, research and review."',b'description: Use for Teraphy work: plan, build, research and review.'),'router:frontmatter'))
    cases.append(fails('references/claude-runtime.md',lambda b:b'', 'runtime:adapter:claude'))
    cases.append(fails('portability.json',lambda b:json.dumps(dict(json.loads(b),adapters={})).encode(), 'runtime:adapter-map'))
    cases.append(fails('references/openai-runtime.md',lambda b:b.replace(b'[shared runtime contract](runtime-contract.md)',b'shared contract'), 'runtime:adapter:openai:shared-contract'))
    cases.append(fails('references/run-contract.md',lambda b:b.replace(b'## Portable handoff fields',b'## Removed handoff fields'), 'runtime:handoff-contract'))
    cases.append(fails('references/hermes-runtime.md',lambda b:b.replace(b'## Acceptance',b'## Removed acceptance'), 'runtime:adapter:hermes:Acceptance'))
    restored=audit(ROOT);assert restored==original,'package was not exactly restored'
    print(json.dumps({'kind':'validator sensitivity only, not agent behavior','cases':cases,'restored':True},indent=2))

if __name__=='__main__':main()
