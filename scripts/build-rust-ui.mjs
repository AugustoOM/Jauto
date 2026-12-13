import {spawnSync} from 'node:child_process';
const result=spawnSync('dx',['build','--web','--package','jauto-web','--release','--debug-symbols','false'],{stdio:'inherit'});
if(result.error)console.error(result.error.message);
process.exit(result.status??1);
