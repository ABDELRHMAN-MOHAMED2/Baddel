using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

// External controller. It refuses to run on a user's interactive desktop.
// It measures only the child executable, never the controller.
class Measure {
    [DllImport("user32")] static extern IntPtr GetThreadDesktop(uint id);
    [DllImport("user32")] static extern bool SetProcessDPIAware();
    [DllImport("kernel32")] static extern uint GetCurrentThreadId();
    [DllImport("user32",CharSet=CharSet.Unicode)] static extern bool GetUserObjectInformation(IntPtr h,int i,StringBuilder s,int n,out int used);
    [DllImport("user32",CharSet=CharSet.Unicode)] static extern IntPtr FindWindow(string cls,string title);
    [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr h,out int pid);
    [DllImport("user32")] static extern IntPtr GetKeyboardLayout(uint tid);
    [DllImport("user32")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32")] static extern IntPtr GetDlgItem(IntPtr h,int id);
    [DllImport("user32")] static extern bool GetClientRect(IntPtr h,out Rectangle r);
    [DllImport("user32")] static extern bool PrintWindow(IntPtr h,IntPtr dc,uint flags);
    [DllImport("user32",CharSet=CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h,uint m,IntPtr wp,IntPtr lp,uint flags,uint timeout,out IntPtr result);
    [DllImport("user32",CharSet=CharSet.Unicode)] static extern bool PostMessage(IntPtr h,uint m,IntPtr wp,IntPtr lp);
    [DllImport("user32",CharSet=CharSet.Unicode)] static extern int SendMessage(IntPtr h,uint m,IntPtr wp,StringBuilder dst);
    [DllImport("user32",CharSet=CharSet.Unicode)] static extern int SendMessage(IntPtr h,uint m,IntPtr wp,string s);
    [DllImport("psapi",SetLastError=true)] static extern bool GetProcessMemoryInfo(IntPtr p,[Out] byte[] buffer,uint size);
    static Process process;
    static IntPtr win,edit;
    static uint thread;
    static string label;
    static string folder;
    static readonly List<string> rows = new List<string>{"build,stage,iteration,private_resident_bytes,working_set_bytes,private_committed_bytes"};
    static void Require(bool ok,string what) {if(!ok)throw new Exception(what);}
    static void Until(Func<bool> cond,string message) {
        for(int i=0;i<500;i++){if(cond())return;Thread.Sleep(10);}
        throw new Exception(message);
    }
    static long Msg(IntPtr h,uint m,long w=0,long l=0) {
        IntPtr val;
        if(SendMessageTimeout(h,m,new IntPtr(w),new IntPtr(l),2,8000,out val)==IntPtr.Zero)throw new Exception("Timed out on "+m.ToString("X"));
        return val.ToInt64();
    }
    static void Click(int id) {Msg(GetDlgItem(win,id),0xf5);}
    static string Read(IntPtr h) {var text=new StringBuilder(200);SendMessage(h,13,new IntPtr(200),text);return text.ToString();}
    static long Layout(){return GetKeyboardLayout(thread).ToInt64();}
    static bool Held(){return Msg(win,0x80f1)!=0;}
    static bool Modifier(int key,bool up){return Msg(win,0x80F0,key,up?1:0)!=0;}
    static void Capture(string path){
        Rectangle rect;GetClientRect(win,out rect);
        using(var img=new Bitmap(rect.Width,rect.Height,PixelFormat.Format24bppRgb))
        using(var g=Graphics.FromImage(img)){
            var dc=g.GetHdc();
            try {Require(PrintWindow(win,dc,1),"PrintWindow");} finally{g.ReleaseHdc(dc);}
            img.Save(Path.Combine(folder,path+".png"),ImageFormat.Png);
        }
    }
    static void Sample(string phase,int count,int pause) {
        var data=new byte[96];
        var resident=new List<long>();var total=new List<long>();var commit=new List<long>();
        for(int i=0;i<count;i++){
            if(pause>0)Thread.Sleep(pause);
            Require(GetProcessMemoryInfo(process.Handle,data,96),"Cannot get process metrics");
            long p=BitConverter.ToInt64(data,80), ws=BitConverter.ToInt64(data,16), c=BitConverter.ToInt64(data,72);
            Require(p>0 && p<=ws,"Private working set unavailable");
            resident.Add(p);total.Add(ws);commit.Add(c);
            rows.Add(String.Format("{0},{1},{2},{3},{4},{5}",label,phase,i,p,ws,c));
        }
        Console.WriteLine("{0}/{1} n={2} private avg {3:F3} MB max {4:F3} MB, WS {5:F3} MB, private commit {6:F3} MB",
            label,phase,count,resident.Average()/1e6,resident.Max()/1e6,total.Average()/1e6,commit.Average()/1e6);
    }
    static void TypeA(){
        SendMessage(edit,12,IntPtr.Zero,"");
        Require(PostMessage(edit,0x100,new IntPtr(65),new IntPtr(0x1E0001)),"key down");
        Require(PostMessage(edit,0x101,new IntPtr(65),new IntPtr(unchecked((int)0xC01E0001))),"key up");
        Until(()=>Read(edit).Length>0,"A produced no text");
        char actual=Read(edit)[0];int lang=(int)(Layout()&1023);
        Require((lang==9 && (actual=='a'||actual=='A')) || (lang==1 && actual=='ش'),"Wrong output "+(int)actual);
        Console.WriteLine("A -> U+"+((int)actual).ToString("X4"));
    }
    static void Run(string file,bool probe,bool pictures,bool atSignIn=false){
        label=probe?"hold-probe":"release";
        var start=new ProcessStartInfo(Path.GetFullPath(file)){UseShellExecute=false,WorkingDirectory=folder};
        string settingsRoot=Path.Combine(folder,"test-"+Guid.NewGuid().ToString("N"));
        start.EnvironmentVariables["LOCALAPPDATA"]=settingsRoot;
        if(atSignIn)start.Arguments="--startup";
        process=Process.Start(start);win=IntPtr.Zero;
        try{
            Until(()=>{
                if(process.HasExited)throw new Exception("Exited during startup "+process.ExitCode);
                IntPtr candidate=FindWindow("BaddelRustV2",null);
                if(candidate==IntPtr.Zero)return false;
                int pid;thread=GetWindowThreadProcessId(candidate,out pid);
                if(pid!=process.Id)return false;
                win=candidate;
                return atSignIn ? GetDlgItem(win,20)!=IntPtr.Zero : IsWindowVisible(win);
            },"Baddel did not open");
            edit=GetDlgItem(win,16);
            Require(edit!=IntPtr.Zero,"missing test box");
            Thread.Sleep(450);
            Require(Read(GetDlgItem(win,18))=="إيقاف مؤقت","hook not running: "+Read(GetDlgItem(win,18)));
            Require(Read(GetDlgItem(win,20)).StartsWith("تشغيل مع ويندوز"),"Arabic startup switch");
            if(atSignIn){
                Require(!IsWindowVisible(win),"unexpected settings at sign-in");
                Sample("startup-tray",20,100);
                using(var duplicate=Process.Start(start)){
                    Require(duplicate.WaitForExit(5000)&&duplicate.ExitCode==0,"duplicate startup process");
                }
                Msg(win,0);
                Require(!IsWindowVisible(win),"duplicate startup raised the window");
                start.Arguments="";
                using(var manual=Process.Start(start)){
                    Require(manual.WaitForExit(5000)&&manual.ExitCode==0,"manual second launch");
                }
                Until(()=>IsWindowVisible(win),"manual launch did not reopen settings");
                Click(10);
                Require(Read(GetDlgItem(win,20)).StartsWith("Start with Windows"),"English startup switch");
                Require(Read(GetDlgItem(win,18))=="Pause","shortcut inactive after sign-in");
                Console.WriteLine("PASS sign-in, duplicate suppression, manual reopen and both languages");
                return;
            }
            if(pictures){
                Capture("Rust-AR");
                Click(12);Thread.Sleep(150);Capture("Rust-Caps-AR");
                Click(11);
                Click(10);Thread.Sleep(250);Capture("Rust-EN");
                Click(12);Thread.Sleep(200);Capture("Rust-Caps");
                Click(18);Thread.Sleep(150);Capture("Rust-Paused");
                return;
            }
            if(!probe){
                Sample("open",15,100);
                Click(17);Until(()=>!IsWindowVisible(win),"didn't hide");
                Sample("tray",20,100);
                Msg(win,0x8003);Until(()=>IsWindowVisible(win),"didn't reopen");
                Click(10);Require(Read(GetDlgItem(win,18))=="Pause","English UI");
                Click(18);Require(Read(GetDlgItem(win,18))=="Resume","pause");
                Click(18);Require(Read(GetDlgItem(win,18))=="Pause","resume");
                Click(10);Click(12);Click(13);Click(11);
                SendMessage(edit,12,IntPtr.Zero,"private sample");
                Msg(win,0x10);Until(()=>!IsWindowVisible(win),"close to tray");
                Require(Read(edit).Length==0,"test not cleared");
                var prefs=File.ReadAllLines(Path.Combine(settingsRoot,"Baddel","preferences.txt"));
                Require(prefs.Length==4 && prefs[0]=="ar" && prefs[1]=="0" && prefs[2]!=prefs[3],"config");
                for(int i=0;i<40;i++){
                    Msg(win,0x8003);Click(10);Click(10);Click(11+i%3);Click(17);
                }
                Sample("tray-40-reopens",20,100);
                Msg(win,0x8003);Click(11);
                Sample("open-again",10,100);
            }else{
                int ctrl=0xA2,alt=0xA4;
                foreach(int key in new[]{ctrl,alt}){
                    long original=Layout();
                    TypeA();
                    Require(!Modifier(key,false),"first modifier");
                    Require(Modifier(ctrl^alt^key,false),"second modifier");
                    Until(()=>Layout()!=original,"hold layout change");
                    Require(Held(),"hold");
                    TypeA();
                    if(key==ctrl)Sample("holding-open",20,75);
                    Require(Modifier(alt,true),"release");
                    Until(()=>Layout()==original,"restoration");
                    Require(!Held(),"still held");Require(Modifier(ctrl,true),"last key");
                    TypeA();
                    Msg(win,0x50,0,(original&1023)==9?0x04010c01:0x04090409);
                    Until(()=>Layout()!=original,"prepare reverse");
                    Thread.Sleep(200);
                }
                Click(12);
                int caps=0x14;
                foreach(int control in new[]{0xA2,0xA3})
                foreach(int first in new[]{control,caps})
                foreach(int release in new[]{control,caps}){
                    long before=Layout();
                    int second=control^caps^first, last=control^caps^release;
                    Require(Modifier(first,false)==(first==caps),"first key passthrough");
                    Require(Modifier(second,false),"both keys held");
                    Until(()=>Layout()!=before,"ctrl caps switch");
                    long temp=Layout();
                    Require(Held(),"ctrl caps not held");
                    Require(Modifier(first,false)&&Modifier(second,false),"no repeats");
                    TypeA();
                    Thread.Sleep(155);
                    Require(Layout()==temp,"ctrl caps lost while held");
                    Require(Modifier(release,true),"first release");
                    Until(()=>Layout()==before,"first key up should restore old layout");
                    Require(!Held(),"stuck after first release");
                    TypeA();
                    Require(Modifier(release,false),"ctrl caps repeated without lifting other key");
                    Until(()=>Layout()==temp,"switch again");
                    Require(Modifier(last,true)&&Modifier(release,true),"release second hold");
                    Until(()=>Layout()==before,"restore after repeat");
                    Console.WriteLine("Ctrl + Caps PASS ctrl={0:x}, first down={1:x}, first up={2:x}",control,first,release);
                    Msg(win,0x50,0,(before&1023)==9?0x04010c01:0x04090409);
                    Until(()=>Layout()!=before,"prepare reverse ctrl caps");
                    Thread.Sleep(155);
                }
                Click(13);Require(Modifier(0xA5,false),"alt");Click(18);
                Require(!Held(),"pause while held");Click(18);Click(12);
                Click(17);Until(()=>!IsWindowVisible(win),"hide");
                long baseline=Layout();
                Modifier(ctrl,false);Require(Modifier(caps,false),"hidden hold");
                Until(()=>Layout()!=baseline,"hidden layout change");
                Sample("holding-tray",20,75);
                Modifier(ctrl,true);Modifier(caps,true);
                Until(()=>Layout()==baseline,"restore hidden");
                for(int i=0;i<500;i++){
                    int control=i%2==0?ctrl:0xA3, first=i%4<2?caps:control, second=first^caps^control;
                    Modifier(first,false);Require(Modifier(second,false),"stress switch");
                    Modifier(second,true);Modifier(first,true);
                }
                Until(()=>Layout()==baseline,"stress restore");
                Sample("tray-500-holds",20,100);
            }
        } finally{
            if(win!=IntPtr.Zero && !process.HasExited){
                PostMessage(win,0x111,new IntPtr(19),IntPtr.Zero);
                if (!process.WaitForExit(6000))throw new Exception("Baddel did not quit");
                Require(process.ExitCode==0,"unexpected exit "+process.ExitCode);
            }
            process.Dispose();
        }
    }
    static int Main(string[] args) {
        SetProcessDPIAware();
        var desktop=new StringBuilder(256);int used;
        GetUserObjectInformation(GetThreadDesktop(GetCurrentThreadId()),2,desktop,512,out used);
        if((!desktop.ToString().StartsWith("CodexSandboxDesktop-")&&!desktop.ToString().StartsWith("BaddelTest-"))||IntPtr.Size!=8)return 2;
        folder=Path.GetFullPath("build");
        try{
            if(args.Length>0 && args[0]=="images")Run(@"build\Baddel.exe",false,true);
            else {
                Run(@"build\Baddel.exe",false,false,true);
                Run(@"build\Baddel.exe",false,false);
                Run(@"build\Probe.exe",true,false);
                File.WriteAllLines(Path.Combine(folder,"memory.csv"),rows.ToArray());
            }
            Console.WriteLine("PASS");return 0;
        }catch(Exception err){Console.WriteLine(err);return 1;}
    }
}
