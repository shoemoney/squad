"""Linux loader proof runs only on Linux; selection/syntax checks also run on Mac."""
import importlib.util
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT=Path(__file__).resolve().parents[2]
spec=importlib.util.spec_from_file_location('delete_proofs',Path(__file__).with_name('delete_proofs.py'))
proofs=importlib.util.module_from_spec(spec);spec.loader.exec_module(proofs)

class Selection(unittest.TestCase):
    def test_platform_selects_real_preload_and_shared_object(self):
        library,command,variable=proofs.receipt_observer(ROOT,Path('/temporary'),'linux')
        self.assertEqual(variable,'LD_PRELOAD');self.assertEqual(library.suffix,'.so')
        self.assertIn('-shared',command);self.assertIn('-fPIC',command);self.assertIn('-ldl',command)
        self.assertIn(str(ROOT/'scripts/e2e/delete_receipt_preload_linux.c'),command)
        self.assertEqual(proofs.receipt_observer(ROOT,Path('/temporary'),'darwin')[2],'DYLD_INSERT_LIBRARIES')
        with self.assertRaises(RuntimeError):proofs.receipt_observer(ROOT,Path('/temporary'),'unsupported')

    @unittest.skipUnless(shutil.which('clang') or shutil.which('cc'),'C compiler required')
    def test_observer_compiles_as_c_without_platform_interpose_extension(self):
        compiler=shutil.which('clang') or shutil.which('cc')
        subprocess.run([compiler,'-std=c11','-D_DEFAULT_SOURCE','-Wall','-Wextra','-Werror','-fsyntax-only',str(ROOT/'scripts/e2e/delete_receipt_preload_linux.c')],check=True,capture_output=True)

@unittest.skipUnless(sys.platform=='linux','native LD_PRELOAD loader proof requires Linux')
class LinuxPreload(unittest.TestCase):
    def test_all_libc_entry_points_preserve_flags_and_collision(self):
        with tempfile.TemporaryDirectory(prefix='receipt-preload-') as d:
            root=Path(d);library,command,variable=proofs.receipt_observer(ROOT,root,'linux')
            subprocess.run(command,check=True,capture_output=True)
            source=root/'probe.c'
            source.write_text(r'''#define _GNU_SOURCE
#include <fcntl.h>
#include <unistd.h>
#include <stdlib.h>
#include <dlfcn.h>
#include <errno.h>
#include <string.h>
int main(int argc,char **argv) {
 if(argc!=5)return 10;
 int directory=open(argv[1],O_RDONLY|O_DIRECTORY); if(directory<0)return 11;
 int fd=openat(directory,".deleted",O_RDONLY); if(fd<0){return 12;}close(fd);
 if(access(argv[2],F_OK)==0)return 13;
 int flags=atoi(argv[4]);
 if(strstr(argv[3],"openat")) {
   int (*call)(int,const char*,int,...)=dlsym(RTLD_DEFAULT,argv[3]);if(!call)return 14;
   fd=call(directory,".deleted",flags,0600);
 } else {
   if(chdir(argv[1]))return 15;
   int (*call)(const char*,int,...)=dlsym(RTLD_DEFAULT,argv[3]);if(!call)return 16;
   fd=call(".deleted",flags,0600);
 }
 if((flags&O_EXCL)&&(flags&O_CREAT))return fd==-1&&errno==EEXIST?0:17;
 if(fd<0){return 18;}close(fd);close(directory);return 0;
}
''')
            binary=root/'probe';subprocess.run(['cc','-Wall','-Wextra','-Werror',str(source),'-o',str(binary),'-ldl'],check=True,capture_output=True)
            for name in ('open','open64','openat','openat64','__open_2','__open64_2','__openat_2','__openat64_2'):
                flags_list=(os.O_WRONLY,) if name.startswith('__') else (os.O_WRONLY,os.O_WRONLY|os.O_TRUNC,os.O_WRONLY|os.O_CREAT,os.O_WRONLY|os.O_CREAT|os.O_EXCL)
                for flags in flags_list:
                    with self.subTest(name=name,flags=flags):
                        gate=root/(name+'-'+str(flags));gate.mkdir();(gate/'release').write_text('continue')
                        receipt=root/'.deleted';receipt.write_text('existing-receipt-canary')
                        result=subprocess.run([str(binary),str(root),str(gate/'entered'),name,str(flags)],env=dict(PATH=os.defpath,LD_PRELOAD=str(library),SQUAD_E2E_DELETE_RECEIPT_BARRIER=str(gate)),capture_output=True,timeout=10)
                        self.assertEqual(result.returncode,0,result.stderr)
                        self.assertTrue((gate/'loaded').is_file())
                        self.assertEqual(int((gate/'entered').read_text()),flags)
                        if flags&os.O_EXCL:self.assertEqual(receipt.read_text(),'existing-receipt-canary')

if __name__=='__main__':unittest.main()
