// Official v0.7.11 release archives, pinned to GitHub's SHA-256 asset digests.
// https://github.com/DioxusLabs/dioxus/releases/tag/v0.7.11
import {appendFileSync,existsSync,mkdirSync,readdirSync,readFileSync,writeFileSync,chmodSync} from 'node:fs';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {join,resolve,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
const releases={
  'win32-x64':['dx-x86_64-pc-windows-msvc.zip','a0a102ccaeae46229fb5f26bc2aa6571eab639e676d91569276120f95f9031b4'],
  'win32-arm64':['dx-aarch64-pc-windows-msvc.zip','f84ec01882d6ab38156ca52c5cb7f4ed46dfd0953d1ea8e7db59c4c15b525c8c'],
  'darwin-arm64':['dx-aarch64-apple-darwin.tar.gz','7175329ce5531c7bc8a0bcd4ff1b09810dc8dab38f4c3fc02ff9c00a107f4132'],
  'darwin-x64':['dx-x86_64-apple-darwin.tar.gz','a2f54e2c44919508b1548d44da17e1a1d8f2c99d5ba51d10195b6dd7e617d85a'],
};
const release=releases[`${process.platform}-${process.arch}`];
if(!release)throw new Error('Use cargo install dioxus-cli --version 0.7.11 --locked on this host.');
const [name,digest]=release;
const directory=resolve(dirname(fileURLToPath(import.meta.url)),'../target/tools/dioxus/0.7.11',`${process.platform}-${process.arch}`);
mkdirSync(directory,{recursive:true});const archive=join(directory,name);
if(!existsSync(archive)){
  const response=await fetch(`https://github.com/DioxusLabs/dioxus/releases/download/v0.7.11/${name}`);
  if(!response.ok)throw new Error(`CLI download failed: ${response.status}`);
  writeFileSync(archive,new Uint8Array(await response.arrayBuffer()));
}
if(createHash('sha256').update(readFileSync(archive)).digest('hex')!==digest)throw new Error('Dioxus CLI archive checksum mismatch');
execFileSync('tar',['-xf',archive,'-C',directory],{stdio:'inherit'});
const binaryName=process.platform==='win32'?'dx.exe':'dx';
function find(path){return readdirSync(path,{withFileTypes:true}).flatMap(entry=>entry.isDirectory()?find(join(path,entry.name)):entry.name===binaryName?[join(path,entry.name)]:[]);}
const matches=find(directory);if(matches.length!==1)throw new Error('Expected one dx executable');
const binary=matches[0];if(process.platform!=='win32')chmodSync(binary,0o755);
console.log(execFileSync(binary,['--version'],{encoding:'utf8',env:{...process.env,DX_TELEMETRY_ENABLED:'false'}}).trim());
if(process.env.GITHUB_PATH)appendFileSync(process.env.GITHUB_PATH,dirname(binary)+'\n');
else console.log(`CLI directory: ${dirname(binary)}`);
