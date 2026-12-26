"""Binary copy/literal delta with SHA-256 validation."""
import hashlib, struct, sys, zlib
from pathlib import Path
BLOCK = 4096
def digest(b): return hashlib.sha256(b).digest()
def create(old, new):
    index = {old[i:i+BLOCK]: i for i in range(0,len(old)-BLOCK+1,BLOCK)}
    out = bytearray()
    pos = 0
    while pos < len(new):
        offset = index.get(new[pos:pos+BLOCK])
        if offset is not None:
            out += b'C' + struct.pack('<II',offset,BLOCK)
            pos += BLOCK
        else:
            start = pos
            pos += 1
            while pos < len(new) and pos-start < 65536 and new[pos:pos+BLOCK] not in index:
                pos += 1
            out += b'L' + struct.pack('<I',pos-start) + new[start:pos]
    return b'MLD1'+digest(old)+digest(new)+struct.pack('<Q',len(new))+zlib.compress(out,9)
def apply(old, patch):
    if len(patch)<76 or patch[:4]!=b'MLD1' or digest(old)!=patch[4:36]:
        raise ValueError('Invalid base')
    size, = struct.unpack_from('<Q',patch,68)
    data=zlib.decompress(patch[76:])
    out=bytearray()
    p=0
    while p<len(data):
        op=data[p:p+1]; p+=1
        if op==b'C':
            offset,n=struct.unpack_from('<II',data,p); p+=8
            if offset+n>len(old): raise ValueError('Invalid copy')
            out+=old[offset:offset+n]
        elif op==b'L':
            n,=struct.unpack_from('<I',data,p); p+=4
            if p+n>len(data): raise ValueError('Invalid literal')
            out+=data[p:p+n]; p+=n
        else: raise ValueError('Invalid opcode')
        if len(out)>size: raise ValueError('Invalid size')
    if len(out)!=size or digest(out)!=patch[36:68]: raise ValueError('Invalid output')
    return out
if __name__=='__main__':
    mode,base,source,target=sys.argv[1:]
    old=Path(base).read_bytes()
    payload=Path(source).read_bytes()
    Path(target).write_bytes(create(old,payload) if mode=='create' else apply(old,payload))
