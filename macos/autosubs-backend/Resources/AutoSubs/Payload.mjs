import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {relativeFile,requireHash} from './BundleFiles.mjs';
const root=path.dirname(fileURLToPath(import.meta.url));
export function targetPayload(version){
 const bridges=JSON.parse(fs.readFileSync(path.join(root,'bootstraps/BOOTSTRAPS.json')));
 const loaders=JSON.parse(fs.readFileSync(path.join(root,'loaders/LOADERS.json')));
 const hosts=JSON.parse(fs.readFileSync(path.join(root,'HOSTS.json')));
 if(bridges.schema!=='OpenCC.MacAutoSubsBootstraps/1'||loaders.schema!=='OpenCC.MacAutoSubsLoaders/1')throw Error('Unsupported AutoSubs payload manifest');
 const bridge=bridges.files.filter(file=>file.version===version),loader=loaders.files.filter(file=>file.version===version);
 if(bridge.length!==1||loader.length!==1||loader[0].bundleId!=='com.autosubs'||loader[0].releaseGuard!==version||loader[0].architecture!=='arm64'||loader[0].officialHostSha256!==hosts.hosts[version]?.officialHostSha256)throw Error('AutoSubs release has no exact guarded payload');
 const bootstrap=relativeFile(path.join(root,'bootstraps'),bridge[0].path),library=relativeFile(path.join(root,'loaders'),loader[0].path);
 requireHash(bootstrap,bridge[0].sha256,bridge[0].bytes);requireHash(library,loader[0].sha256,loader[0].bytes);
 return {bootstrap,library,bootstrapIdentity:bridge[0],loaderIdentity:loader[0]};
}
