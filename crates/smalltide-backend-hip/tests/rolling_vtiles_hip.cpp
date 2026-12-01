// Direct parity check against the existing tiled reader. Run with a gfx1201 HSACO.
#include <hip/hip_runtime.h>
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>
#define HIP(x) do { auto e=(x); if(e!=hipSuccess){fprintf(stderr,"%s: %s\n",#x,hipGetErrorString(e)); exit(2);} } while(0)
template<class T> T* alloc(size_t n) { T* p; HIP(hipMalloc(&p,n*sizeof(T))); return p; }
template<class T> void upload(T* p, const std::vector<T>& a) { HIP(hipMemcpy(p,a.data(),a.size()*sizeof(T),hipMemcpyHostToDevice)); }
int main(int argc,char** argv) {
 if(argc!=2) return 2;
 hipModule_t mod; hipFunction_t prod,attn;
 HIP(hipModuleLoad(&mod,argv[1]));
 HIP(hipModuleGetFunction(&prod,mod,"smalltide_kv_v_tiles_f16"));
 HIP(hipModuleGetFunction(&attn,mod,"smalltide_attn_prefill_wmma_vt"));
 const unsigned heads=4, kvh=1, rows=80, maxseq=8704, pages=maxseq/256;
 std::vector<unsigned> table(pages); for(unsigned i=0;i<pages;i++) table[i]=pages-1-i;
 std::vector<unsigned char> kh(maxseq*128),vh(maxseq*128);
 for(unsigned i=0;i<kh.size();i++){kh[i]=(i*13u+i/128)%48; vh[i]=(i*7u+i/128)%48;}
 std::vector<float> scales(maxseq,0.2f), q4scales(maxseq*4), qh(rows*heads*128), sinks(rows*heads), rel(rows*heads*32);
 for (auto &s : q4scales) { unsigned bits=0x2c003000u; std::memcpy(&s,&bits,4); }
 for(unsigned i=0;i<qh.size();i++) qh[i]=float(int(i%31)-15)*0.013f;
 for(unsigned i=0;i<sinks.size();i++) sinks[i]=float(int(i%11)-5)*0.02f;
 for(unsigned i=0;i<rel.size();i++) rel[i]=float(int(i%17)-8)*0.001f;
 auto k=alloc<unsigned char>(kh.size()),v=alloc<unsigned char>(vh.size()); auto ks=alloc<float>(scales.size()),vs=alloc<float>(q4scales.size());
 auto q=alloc<float>(qh.size()),sn=alloc<float>(sinks.size()),rt=alloc<float>(rel.size()); auto pt=alloc<unsigned>(pages);
 auto out=alloc<float>(qh.size()); auto vt=alloc<unsigned char>(maxseq*256); auto state=alloc<float>(rows*heads*4*145);
 upload(k,kh);upload(v,vh);upload(ks,scales);upload(vs,scales);upload(q,qh);upload(sn,sinks);upload(rt,rel);upload(pt,table);
 auto run=[&](unsigned pos0,bool rolling,unsigned vq4,unsigned off,unsigned r){
  unsigned nq=heads,nk=kvh,ms=maxseq,win=0,re=32,end=pos0+r-1,lo=0; float inv=1.0f/std::sqrt(128.0f);
  float* qr=q+off*heads*128; float* sr=sn+off*heads; float* rr=rt+off*heads*32;
  for(;;){unsigned hi=rolling?std::min(end,lo+8191):end,base=rolling?lo:0,first=lo==0,last=hi==end; void* vtp=vt; void* sp=rolling?state:nullptr;
   void* pa[]={&vtp,&v,&vs,&nk,&ms,&win,&lo,&hi,&pt,&vq4,&base};
   HIP(hipModuleLaunchKernel(prod,nk,(hi-lo)/16+1,1,128,1,1,0,nullptr,pa,nullptr));
   void* aa[]={&out,&qr,&k,&ks,&v,&vs,&rr,&sr,&nq,&nk,&ms,&win,&pos0,&re,&inv,&r,&pt,&vq4,&vtp,&sp,&lo,&hi,&first,&last};
   HIP(hipModuleLaunchKernel(attn,nk,(r*heads+15)/16,1,128,1,1,0,nullptr,aa,nullptr));
   if(last) break; lo+=8192;
  }
  std::vector<float> result(r*heads*128);HIP(hipMemcpy(result.data(),out,result.size()*sizeof(float),hipMemcpyDeviceToHost));return result;
 };
 for(unsigned vq4: {0u,1u}) for(unsigned end: {8191u,8192u,8193u,8357u}){
  if(vq4) upload(vs,q4scales); else upload(vs,scales);
  auto a=run(end-rows,false,vq4,0,rows),b=run(end-rows,true,vq4,0,rows);size_t mismatch=0; float maxdiff=0;
  for(size_t i=0;i<a.size();i++){if(std::memcmp(&a[i],&b[i],sizeof(float))) mismatch++;maxdiff=std::max(maxdiff,std::fabs(a[i]-b[i]));}
  printf("vq4=%u positions=%u bit_mismatch=%zu max_abs=%g\n",vq4,end,mismatch,maxdiff);
  if(mismatch) return 1;
 }
 for(unsigned vq4: {0u,1u}) {
  if(vq4) upload(vs,q4scales); else upload(vs,scales);
  auto full=run(8277,true,vq4,0,80); auto a=run(8277,true,vq4,0,40); auto b=run(8317,true,vq4,40,40);
  a.insert(a.end(),b.begin(),b.end()); size_t mismatch=0;
  for(size_t i=0;i<full.size();i++) if(std::memcmp(&full[i],&a[i],4)) mismatch++;
  printf("vq4=%u segmented_bit_mismatch=%zu\n",vq4,mismatch); if(mismatch) return 1;
 }
 upload(vs,q4scales);
 auto before=run(8277,true,1,0,80);
 auto changed=vh;
 for(unsigned p=0;p<256;p++) for(unsigned d=0;d<64;d++) changed[((pages-1)*256+p)*64+d]=0xff;
 upload(v,changed);
 auto after=run(8277,true,1,0,80); size_t affected=0;
 for(size_t i=0;i<before.size();i++) if(std::memcmp(&before[i],&after[i],4)) affected++;
 printf("early_range_changed_values=%zu\n",affected); if(!affected) return 1;
 HIP(hipModuleUnload(mod)); return 0;
}
