import init, {assess_service, assess_adequacy, explore_source} from './pkg/anchor_web.js';
try {
  await init();
  self.postMessage({type:'ready'});
  self.onmessage = ({data}) => {
    try {
      if(data.type === 'source') {
        if(typeof data.input !== 'string') throw new Error('Expected a source-view query');
        self.postMessage({type:'source-result',id:data.id,canonical:explore_source(data.input)});return;
      }
      if(typeof data.service !== 'string' || typeof data.adequacy !== 'string') throw new Error('Expected synthetic text inputs');
      const service = assess_service(data.service);
      const adequacy = assess_adequacy(data.adequacy);
      self.postMessage({type:'result',id:data.id,service,adequacy});
    } catch(error) {
      self.postMessage({type:'error',id:data.id,message:String(error)});
    }
  };
} catch(error) { self.postMessage({type:'fatal',message:String(error)}); }
