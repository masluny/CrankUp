using System;
using System.IO;
using System.Xml;
using System.Xml.Linq;
using System.Text;
using System.Linq;
using System.Globalization;
using System.Collections.Generic;
using System.Runtime.InteropServices;

namespace CrankUp {
public static class Catalog {
    public static readonly XElement Root=Load();
    static XElement Load(){
        using(var stream=System.Reflection.Assembly.GetExecutingAssembly().GetManifestResourceStream("CrankUp.catalog.xml")){
            if(stream==null)throw new InvalidDataException("The effect catalogue is missing.");
            var root=XDocument.Load(stream).Root;
            if(root==null||root.Name!="catalog"||(int?)root.Attribute("version")!=1)throw new InvalidDataException("Unknown effect catalogue.");
            return root;
        }
    }
    public static double[] Numbers(string list){
        return (list??"").Split(new[]{' '},StringSplitOptions.RemoveEmptyEntries).Select(x=>XmlConvert.ToDouble(x)).ToArray();
    }
}
// A dial with labels is a stepped choice (key, scale, interval): values 0, 1, 2 ... show as the labels.
public class Dial {
    public string Name,Unit; public double Min,Max,Default,Step; public bool Log; public string[] Labels;
    public Dial(string name,string unit,double min,double max,double initial,double step,bool log=false,string[] labels=null) {
        Name=name;Unit=unit;Min=min;Max=max;Default=initial;Step=step;Log=log;Labels=labels;
    }
    public double Limit(double v) {
        if(double.IsNaN(v)||double.IsInfinity(v)) throw new InvalidDataException("Invalid parameter value.");
        return Math.Max(Min,Math.Min(Max,v));
    }
    public string Number(double v) {
        if(Labels!=null)return Labels[Math.Max(0,Math.Min(Labels.Length-1,(int)Math.Round(v)))];
        return v.ToString(Step<.1?"0.00":Step<1?"0.0":"0",CultureInfo.InvariantCulture);
    }
    public string Display(double v) {return Unit.Length==0?Number(v):Number(v)+" "+Unit;}
}
public class EffectType {
    public string Name,Group,Color,Shape,About; public Dial[] Dials;
    public EffectType(string name,string group,string color,string shape,string about,params Dial[] d) {
        Name=name;Group=group;Color=color;Shape=shape;About=about;Dials=d;
    }
    // Effects, their controls and the menu order come from the shared catalogue
    // (shared/catalog.xml, embedded as a resource). The index is the engine kind.
    public static readonly EffectType[] All=Catalog.Root.Element("effects").Elements("effect").Select(e=>new EffectType(
        (string)e.Attribute("name"),(string)e.Attribute("group"),(string)e.Attribute("color"),(string)e.Attribute("icon"),(string)e.Element("about"),
        e.Elements("dial").Select(d=>new Dial((string)d.Attribute("name"),(string)d.Attribute("unit"),(double)d.Attribute("min"),(double)d.Attribute("max"),
            (double)d.Attribute("default"),(double)d.Attribute("step"),(bool?)d.Attribute("log")??false,
            Labels((string)d.Attribute("labels")))).ToArray())).ToArray();
    static string[] Labels(string list){return string.IsNullOrEmpty(list)?null:list.Split('|');}
    public static readonly int[] MenuOrder=Catalog.Numbers((string)Catalog.Root.Element("menu").Attribute("order")).Select(v=>(int)v).ToArray();
}
public class Impulse {
    public string Name; public int Rate; public float[] Data;
    public static Impulse Wav(string path) {
        using(var file=File.OpenRead(path)) using(var r=new BinaryReader(file)) {
            Func<string> tag=()=>Encoding.ASCII.GetString(r.ReadBytes(4));
            if(tag()!="RIFF") throw new InvalidDataException("Choose a RIFF WAV file.");
            r.ReadUInt32(); if(tag()!="WAVE") throw new InvalidDataException("The WAVE header is missing.");
            int format=0,channels=0,rate=0,align=0,bits=0;long data=-1,len=0;
            while(file.Position+8<=file.Length) {
                string chunk=tag();long size=r.ReadUInt32(),start=file.Position;
                if(size>file.Length-start) throw new InvalidDataException("The WAV file is incomplete.");
                if(chunk=="fmt "&&size>=16) {
                    format=r.ReadUInt16();channels=r.ReadUInt16();rate=r.ReadInt32();r.ReadUInt32();align=r.ReadUInt16();bits=r.ReadUInt16();
                    if(format==65534&&size>=40) {file.Position=start+24;var sub=new Guid(r.ReadBytes(16));
                        format=sub==new Guid("00000001-0000-0010-8000-00aa00389b71")?1:sub==new Guid("00000003-0000-0010-8000-00aa00389b71")?3:0;}
                }else if(chunk=="data"&&data<0){data=start;len=size;}
                file.Position=start+size+(size%2);
            }
            bool valid=(format==1&&(bits==8||bits==16||bits==24||bits==32))||(format==3&&(bits==32||bits==64));
            if(!valid||channels<1||channels>2||rate<8000||rate>384000||align!=channels*(bits/8)||data<0||len<align)
                throw new InvalidDataException("Use a mono or stereo WAV, PCM 8–32-bit or float 32/64-bit.");
            file.Position=data;var samples=new float[(int)Math.Min(65536,len/align)];
            for(int i=0;i<samples.Length;i++) {
                double sum=0;
                for(int c=0;c<channels;c++) {
                    double v;
                    if(format==3) v=bits==32?r.ReadSingle():r.ReadDouble();
                    else if(bits==8) v=(r.ReadByte()-128)/128.0;
                    else if(bits==16) v=r.ReadInt16()/32768.0;
                    else if(bits==24) {int x=r.ReadByte()|(r.ReadByte()<<8)|(r.ReadByte()<<16);v=(x-((x&0x800000)!=0?0x1000000:0))/8388608.0;}
                    else v=r.ReadInt32()/2147483648.0;
                    if(double.IsNaN(v)||double.IsInfinity(v)||Math.Abs(v)>8) throw new InvalidDataException("The WAV file contains invalid samples.");
                    sum+=v;
                }
                samples[i]=(float)(sum/channels);
            }
            if(!samples.Any(x=>Math.Abs(x)>1e-10))throw new InvalidDataException("The impulse contains only silence.");
            return new Impulse{Name=Path.GetFileName(path),Rate=rate,Data=samples};
        }
    }
}
public class Pedal {
    static int serial; public readonly int Id=++serial;
    public int Kind;public bool Enabled=true;public double[] Values;public Impulse IR;
    public Pedal(int kind,params double[] initial) {
        Kind=kind;var ds=EffectType.All[kind].Dials;
        Values=ds.Select((d,i)=>i<initial.Length?d.Limit(initial[i]):d.Default).ToArray();
    }
    public Pedal Duplicate(){return new Pedal(Kind,Values){Enabled=Enabled,IR=IR};}
}
/// CrankUp was called Copperline until 2.3. Presets keep the same XML under a new root and
/// extension; the old ones still open. The first start copies the old session and device choice once.
public static class Legacy {
    public const string Filter="CrankUp preset (*.crankup)|*.crankup",OpenFilter="CrankUp preset (*.crankup;*.copper)|*.crankup;*.copper";
    public static bool Migrate(string oldFolder,string newFolder){
        if(Directory.Exists(newFolder)||!Directory.Exists(oldFolder))return false;
        Directory.CreateDirectory(newFolder);
        string session=Path.Combine(oldFolder,"session.copper"),device=Path.Combine(oldFolder,"device.xml");
        if(File.Exists(session))File.Copy(session,Path.Combine(newFolder,"session.crankup"));
        if(File.Exists(device))File.Copy(device,Path.Combine(newFolder,"device.xml"));
        return true;
    }
}
/// device.xml: a saved ASIO driver that is not installed right now stays saved, with its input and
/// output pair, until another device is applied in Settings. The macOS app keeps an unplugged device the same way.
public static class DeviceSettings {
    static readonly string[] kept={"driver","input","outputPair"};
    public static XElement Keep(XElement current,XElement missing){
        if(missing!=null)foreach(string name in kept){var a=missing.Attribute(name);if(a!=null)current.SetAttributeValue(name,a.Value);}
        return current;
    }
}
/// One of the user's own presets: a .crankup file in the My Presets folder.
public class UserPreset {
    public string Location,Name; public int[] Kinds; public DateTime Modified;
}
/// My Presets: the user's .crankup files in %LOCALAPPDATA%\CrankUp\Presets, sorted by name.
/// Names are unique (ignoring case) and every change is written at once.
/// The macOS app follows the same rules (macos/Sources/CrankUp/Library.swift).
public class PresetLibrary {
    public readonly string Folder;
    public List<UserPreset> Items=new List<UserPreset>();
    static readonly string[] reserved={"CON","PRN","AUX","NUL","COM1","COM2","COM3","COM4","COM5","COM6","COM7","COM8","COM9","LPT1","LPT2","LPT3","LPT4","LPT5","LPT6","LPT7","LPT8","LPT9"};
    public PresetLibrary(string folder){Folder=folder;Reload();}
    public void Reload(){
        var list=new List<UserPreset>();
        if(Directory.Exists(Folder))
            foreach(string file in Directory.GetFiles(Folder,"*.crankup")){
                // A damaged file stays on disk but is not listed.
                try{var rig=Rig.Read(file);list.Add(new UserPreset{Location=file,Name=rig.Name,Kinds=rig.Pedals.Select(p=>p.Kind).ToArray(),Modified=File.GetLastWriteTime(file)});}
                catch(Exception){}
            }
        Items=list.OrderBy(p=>p.Name,StringComparer.CurrentCultureIgnoreCase).ToList();
    }
    public static string Clean(string name){name=(name??"").Trim();return name.Length>100?name.Substring(0,100).TrimEnd():name;}
    public UserPreset Named(string name){return Items.FirstOrDefault(p=>string.Equals(p.Name,Clean(name),StringComparison.CurrentCultureIgnoreCase));}
    public UserPreset At(string location){return location==null?null:Items.FirstOrDefault(p=>Same(p.Location,location));}
    public static bool Same(string a,string b){
        return a!=null&&b!=null&&string.Equals(Path.GetFullPath(a),Path.GetFullPath(b),StringComparison.OrdinalIgnoreCase);
    }
    // A file for the name that no other preset uses. Characters a file name cannot hold become dashes.
    string FileFor(string name,string keeping){
        var invalid=Path.GetInvalidFileNameChars();
        string stem=new string(name.Select(c=>invalid.Contains(c)?'-':c).ToArray()).TrimEnd('.',' ');
        if(stem.Length==0)stem="Preset";
        if(reserved.Contains(stem.ToUpperInvariant()))stem+="-";
        string candidate=Path.Combine(Folder,stem+".crankup");
        for(int n=2;File.Exists(candidate)&&!Same(candidate,keeping);n++)candidate=Path.Combine(Folder,stem+" "+n+".crankup");
        return candidate;
    }
    static void Write(Rig rig,string name,string location){new Rig{Name=name,Master=rig.Master,Pedals=rig.Pedals}.Write(location);}
    /// Saves the rig as the name. A preset that already has the name is replaced.
    public string Save(Rig rig,string name){
        name=Clean(name);if(name.Length==0)throw new InvalidDataException("Give the preset a name.");
        Directory.CreateDirectory(Folder);
        var existing=Named(name);string location=existing!=null?existing.Location:FileFor(name,null);
        Write(rig,name,location);Reload();return location;
    }
    /// Writes the rig over an existing preset and keeps the preset's name.
    public void Update(UserPreset item,Rig rig){Write(rig,item.Name,item.Location);Reload();}
    public string Rename(UserPreset item,string name){
        name=Clean(name);if(name.Length==0)throw new InvalidDataException("Give the preset a name.");
        var other=Named(name);
        if(other!=null&&!Same(other.Location,item.Location))throw new InvalidDataException("A preset named “"+name+"” already exists.");
        var rig=Rig.Read(item.Location);string location=FileFor(name,item.Location);
        Write(rig,name,location);
        if(!Same(location,item.Location))File.Delete(item.Location);
        Reload();return location;
    }
    public string Duplicate(UserPreset item){return Save(Rig.Read(item.Location),Free(item.Name+" copy"));}
    /// Moves the preset to the Recycle Bin, so a mistake can be undone.
    public void Delete(UserPreset item){
        Microsoft.VisualBasic.FileIO.FileSystem.DeleteFile(item.Location,Microsoft.VisualBasic.FileIO.UIOption.OnlyErrorDialogs,
            Microsoft.VisualBasic.FileIO.RecycleOption.SendToRecycleBin);
        Reload();
    }
    /// Copies preset files into My Presets. A name that is taken gets a number.
    public List<string> Add(IEnumerable<string> files){
        var added=new List<string>();
        foreach(string file in files){var rig=Rig.Read(file);added.Add(Save(rig,Free(rig.Name)));}
        return added;
    }
    /// The name, or "name 2", "name 3" … whichever no preset uses yet.
    public string Free(string name){
        string stem=Clean(name);if(stem.Length==0)stem="My Preset";
        string candidate=stem;for(int n=2;Named(candidate)!=null;n++)candidate=stem+" "+n;
        return candidate;
    }
}
public class Rig {
    public string Name;public double Master=-6;public List<Pedal> Pedals=new List<Pedal>();
    public static readonly string[] Names=FactoryPresets.All.Select(t=>t.Name).ToArray();
    public static readonly string[] Hints=FactoryPresets.All.Select(t=>t.Hint).ToArray();
    public static Rig Factory(int index){return FactoryPresets.All[index].Create();}
    public void Write(string filename) {
        var root=new XElement("crankup",new XAttribute("version",1),new XAttribute("name",Name),new XAttribute("master",Master));
        foreach(var p in Pedals) {
            var e=new XElement("pedal",new XAttribute("kind",p.Kind),new XAttribute("on",p.Enabled));
            foreach(var v in p.Values) e.Add(new XElement("value",v));
            if(p.IR!=null) {var data=new byte[p.IR.Data.Length*4];Buffer.BlockCopy(p.IR.Data,0,data,0,data.Length);
                e.Add(new XElement("impulse",new XAttribute("name",p.IR.Name),new XAttribute("rate",p.IR.Rate),Convert.ToBase64String(data)));}
            root.Add(e);
        }
        string tmp=filename+"."+Guid.NewGuid().ToString("N")+".tmp";
        try{new XDocument(root).Save(tmp);if(File.Exists(filename))File.Replace(tmp,filename,null);else File.Move(tmp,filename);}
        finally{if(File.Exists(tmp))File.Delete(tmp);}
    }
    public static Rig Read(string filename) {
        using(var reader=XmlReader.Create(filename,new XmlReaderSettings{DtdProcessing=DtdProcessing.Prohibit,XmlResolver=null,MaxCharactersInDocument=10000000})) {
            var root=XDocument.Load(reader).Root;
            if(root==null||(root.Name!="crankup"&&root.Name!="copperline")||(int?)root.Attribute("version")!=1)throw new InvalidDataException("Unknown preset format.");
            var result=new Rig{Name=((string)root.Attribute("name")??"My Preset").Trim(),Master=(double?)root.Attribute("master")??-6};
            if(result.Name.Length>100)result.Name=result.Name.Substring(0,100);
            if(double.IsNaN(result.Master)||double.IsInfinity(result.Master)||result.Master< -60||result.Master>6)throw new InvalidDataException("Invalid output level.");
            foreach(var e in root.Elements("pedal")) {
                int k=(int)e.Attribute("kind");
                if(k<0||k>=EffectType.All.Length||result.Pedals.Count>=24)throw new InvalidDataException("Invalid effect chain.");
                var p=new Pedal(k,e.Elements("value").Select(x=>(double)x).ToArray()){Enabled=(bool?)e.Attribute("on")??true};
                var ir=e.Element("impulse");
                if(ir!=null) {
                    int hz=(int)ir.Attribute("rate");byte[] bytes=Convert.FromBase64String(ir.Value);
                    if(k!=4||hz<8000||hz>384000||bytes.Length<4||bytes.Length%4!=0||bytes.Length>65536*4)throw new InvalidDataException("Invalid impulse in the preset.");
                    float[] samples=new float[bytes.Length/4];Buffer.BlockCopy(bytes,0,samples,0,bytes.Length);
                    if(samples.Any(v=>float.IsNaN(v)||float.IsInfinity(v)||Math.Abs(v)>8))throw new InvalidDataException("Invalid impulse samples.");
                    p.IR=new Impulse{Name=(string)ir.Attribute("name")??"Custom impulse",Rate=hz,Data=samples};
                }
                result.Pedals.Add(p);
            }
            return result;
        }
    }
}
public static class Native {
    const string Lib="CrankUpDSP.dll";
    [StructLayout(LayoutKind.Sequential)]public struct Spec{public int Id,Kind,On;public float A,B,C,D,E,F,G,H;}
    // Up to eight parameters per effect, as engine/dsp.hpp Spec; missing ones are zero.
    public static Spec Make(int id,int kind,bool on,double[] v){
        return new Spec{Id=id,Kind=kind,On=on?1:0,A=At(v,0),B=At(v,1),C=At(v,2),D=At(v,3),E=At(v,4),F=At(v,5),G=At(v,6),H=At(v,7)};
    }
    static float At(double[] v,int i){return i<v.Length?(float)v[i]:0f;}
    [StructLayout(LayoutKind.Sequential)]public struct Info{public int Frames,Inputs,Outputs,InputLatency,OutputLatency;public double Rate;}
    [StructLayout(LayoutKind.Sequential)]public struct Metrics{public float Input,Output,Load;public int Overruns,Resyncs,Reset,OutputDrops;}
    [DllImport(Lib)]public static extern void fxClose();
    [DllImport(Lib,CharSet=CharSet.Unicode,ExactSpelling=true)]public static extern int fxAttach(string clsid,IntPtr parent);
    [DllImport(Lib,CharSet=CharSet.Unicode,ExactSpelling=true)]public static extern int fxChannel(int input,StringBuilder buffer,int capacity);
    [DllImport(Lib)]public static extern void fxInfo(out Info info);
    [DllImport(Lib)]public static extern int fxPrepare(int input);
    [DllImport(Lib,CharSet=CharSet.Unicode,ExactSpelling=true)]public static extern int fxPrepareRoute(int input,int firstOutput,string endpoint);
    [DllImport(Lib,CharSet=CharSet.Unicode,ExactSpelling=true)]public static extern int fxPrepareSized(int input,int firstOutput,string endpoint,int requested);
    [DllImport(Lib)]public static extern double fxWindowsPeriodMs();
    [DllImport(Lib,CharSet=CharSet.Unicode,ExactSpelling=true)]public static extern int fxChannelName(int index,int isInput,StringBuilder name,int capacity);
    [DllImport(Lib)]public static extern int fxEndpoints();
    [DllImport(Lib,CharSet=CharSet.Unicode,ExactSpelling=true)]public static extern int fxEndpoint(int i,StringBuilder id,int size,StringBuilder name,int nameSize);
    [DllImport(Lib)]public static extern int fxStart();
    [DllImport(Lib,CharSet=CharSet.Unicode,ExactSpelling=true)]public static extern int fxShare(int enabled,int parallel,string endpoint);
    [DllImport(Lib)]public static extern int fxPanel();
    [DllImport(Lib)]public static extern void fxMetrics(out Metrics result);
    [DllImport(Lib)]public static extern int fxIR(int id,[In]float[] samples,int count,int rate);
    [DllImport(Lib)]public static extern int fxGraph([In]Spec[] pedals,int count,float input,float output,int bypass);
    [DllImport(Lib)]static extern IntPtr fxError();
    public static void Check(int result){if(result==0)throw new InvalidOperationException(Marshal.PtrToStringUni(fxError())??"Audio engine error.");}
}
}
