import {spawnSync,execFileSync} from 'node:child_process';
import {cpSync,mkdirSync,readdirSync,readFileSync,rmSync,symlinkSync,writeFileSync,lstatSync} from 'node:fs';
import {resolve,relative,join,isAbsolute,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {createHash} from 'node:crypto';
const root=resolve(dirname(fileURLToPath(import.meta.url)),'..');
const distribution=join(root,'target/distribution');
function run(command,args){const result=spawnSync(command,args,{cwd:root,stdio:'inherit'});if(result.error)throw result.error;if(result.status!==0)throw new Error(`${command} failed (${result.status})`);}
function clean(path){const rel=relative(distribution,resolve(path));if(!rel||rel.startsWith('..')||isAbsolute(rel))throw new Error(`Unsafe staging path: ${path}`);rmSync(path,{recursive:true,force:true});mkdirSync(path,{recursive:true});}
function bundle(out,target,types){clean(out);run('dx',['bundle','--desktop','--package','jauto-desktop','--release','--locked','--out-dir',out,...(target?['--target',target]:[]),...types.flatMap(type=>['--package-types',type])]);}
function appAt(out){const apps=readdirSync(out).filter(name=>name.endsWith('.app'));if(apps.length!==1)throw new Error(`Expected one app in ${out}`);return join(out,apps[0]);}
let out;
if(process.platform==='win32'){
  out=join(distribution,'windows');bundle(out,null,['msi','nsis']);
}else if(process.platform==='darwin'){
  const arm=join(distribution,'macos-arm64'),intel=join(distribution,'macos-x64');
  bundle(arm,'aarch64-apple-darwin',['macos']);bundle(intel,'x86_64-apple-darwin',['macos']);
  out=join(distribution,'macos');clean(out);
  const armApp=appAt(arm),intelApp=appAt(intel),app=join(out,'Jauto.app');cpSync(armApp,app,{recursive:true});
  const mergeMachO=(path)=>{for(const entry of readdirSync(path,{withFileTypes:true})){
    const absolute=join(path,entry.name);if(entry.isDirectory())mergeMachO(absolute);
    else if(!lstatSync(absolute).isSymbolicLink()&&execFileSync('file',['-b',absolute],{encoding:'utf8'}).includes('Mach-O')){
      const rel=relative(armApp,absolute),dest=join(app,rel);run('lipo',['-create',absolute,join(intelApp,rel),'-output',dest]);run('lipo',[dest,'-verify_arch','arm64','x86_64']);
    }
  }};mergeMachO(armApp);
  run('codesign',['--force','--deep','--sign','-',app]);run('codesign',['--verify','--deep','--strict',app]);
  const stage=join(distribution,'macos-dmg-stage');clean(stage);cpSync(app,join(stage,'Jauto.app'),{recursive:true});symlinkSync('/Applications',join(stage,'Applications'));
  const version=/^version\s*=\s*"([^"]+)"/m.exec(readFileSync(join(root,'Cargo.toml'),'utf8'))[1];
  run('hdiutil',['create','-volname','Jauto','-srcfolder',stage,'-ov','-format','UDZO',join(out,`Jauto_${version}_universal.dmg`)]);
}else{throw new Error('Desktop installers require Windows or macOS.');}
const files=readdirSync(out).filter(name=>/\.(msi|exe|dmg)$/.test(name));
if(files.length!==(process.platform==='win32'?2:1))throw new Error('Missing installer artifacts');
const artifacts=files.map(name=>({name,sha256:createHash('sha256').update(readFileSync(join(out,name))).digest('hex')}));
writeFileSync(join(out,'SHA256SUMS.txt'),artifacts.map(({name,sha256})=>`${sha256}  ${name}`).join('\n')+'\n');
writeFileSync(join(out,'manifest.json'),JSON.stringify({commit:execFileSync('git',['rev-parse','HEAD'],{cwd:root,encoding:'utf8'}).trim(),dirty:Boolean(execFileSync('git',['status','--porcelain'],{cwd:root,encoding:'utf8'}).trim()),platform:process.platform,architecture:process.platform==='darwin'?'universal':'x64',signing:process.platform==='darwin'?'adhoc':'unsigned',artifacts},null,2)+'\n');
