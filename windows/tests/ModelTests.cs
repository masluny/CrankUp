using System;
using System.IO;
using System.Linq;
using System.Text;
using CrankUp;
class ModelTests {
    static void Check(bool passed,string why){if(!passed)throw new Exception(why);}
    static void ExportTones(string path){
        var culture=System.Globalization.CultureInfo.InvariantCulture;
        using(var output=new StreamWriter(path,false,new UTF8Encoding(false))){
            for(int i=0;i<Rig.Names.Length;i++){
                var rig=Rig.Factory(i);
                output.WriteLine(string.Format(culture,"{0} {1} {2}",i,rig.Master,rig.Pedals.Count));
                foreach(var p in rig.Pedals){
                    var line=new StringBuilder(p.Kind.ToString(culture));
                    for(int j=0;j<8;j++)line.Append(' ').Append((j<p.Values.Length?p.Values[j]:0).ToString(culture));
                    output.WriteLine(line.ToString());
                }
            }
        }
    }
    static int Main(string[] args) {
        if(args.Length==2 && args[0]=="--export-tones"){ExportTones(args[1]);return 0;}
        string temp=Path.Combine(Path.GetTempPath(),"crankup-tests-"+Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(temp);
        try{
            var published=FactoryPresets.BankEntries().SelectMany(x=>x).OrderBy(x=>x).ToArray();
            Check(published.SequenceEqual(Enumerable.Range(0,Rig.Names.Length)),"duplicate or hidden factory preset");
            Check(Rig.Names.Distinct().Count()==Rig.Names.Length,"duplicate names");
            for(int i=0;i<Rig.Names.Length;i++){
                var a=Rig.Factory(i);var b=Rig.Factory(i);
                Check((i==4)==(a.Pedals.Count==0),"unexpected empty factory preset");
                if(a.Pedals.Count>0){
                    a.Pedals[0].Enabled=false;a.Pedals[0].Values[0]=12345;
                    Check(b.Pedals[0].Enabled&&b.Pedals[0].Values[0]!=12345,"shared editable factory state");
                }
            }
            string path=Path.Combine(temp,"preset.crankup"),wav=Path.Combine(temp,"ir.wav");
            using(var w=new BinaryWriter(File.Create(wav))){
                Action<string> tag=s=>w.Write(Encoding.ASCII.GetBytes(s));
                tag("RIFF");w.Write(48);tag("WAVE");tag("fmt ");w.Write(16);w.Write((short)1);w.Write((short)2);
                w.Write(96000);w.Write(576000);w.Write((short)6);w.Write((short)24);tag("data");w.Write(12);
                w.Write(new byte[]{0,0,0x40,0,0,0x20,0,0,0x80,0,0,0x80});
            }
            var ir=Impulse.Wav(wav);
            Check(ir.Rate==96000&&ir.Data.Length==2&&ir.Data[0]==.375f&&ir.Data[1]==-1,"stereo PCM24 downmix");
            var rig=Rig.Factory(3);rig.Name="Żółty – próba";rig.Master=-8.5;
            var cab=rig.Pedals.First(p=>p.Kind==4);cab.IR=ir;cab.Enabled=false;
            rig.Pedals.Add(cab.Duplicate());rig.Write(path);rig.Write(path);
            var read=Rig.Read(path);Check(read.Name==rig.Name&&read.Master==rig.Master&&read.Pedals.Count==7,"preset metadata");
            for(int i=0;i<7;i++) {var a=rig.Pedals[i];var b=read.Pedals[i];
                Check(a.Kind==b.Kind&&a.Enabled==b.Enabled&&a.Values.SequenceEqual(b.Values),"effect data");
                if(a.IR!=null)Check(a.IR.Rate==b.IR.Rate&&a.IR.Data.SequenceEqual(b.IR.Data),"embedded impulse");}
            bool rejected=false;
            File.WriteAllText(path,"<crankup version='1' name='x'><pedal kind='123' /></crankup>");
            try{Rig.Read(path);}catch(InvalidDataException){rejected=true;}Check(rejected,"invalid preset accepted");
            // Presets saved before the rename still open.
            rig.Write(path);File.WriteAllText(path,File.ReadAllText(path).Replace("<crankup ","<copperline ").Replace("</crankup>","</copperline>"));
            var legacy=Rig.Read(path);Check(legacy.Name==rig.Name&&legacy.Pedals.Count==rig.Pedals.Count,"Copperline preset");
            // The first start copies the Copperline session once and never overwrites CrankUp settings.
            string oldDir=Path.Combine(temp+"-old"),newDir=Path.Combine(temp+"-new");
            try{
                Directory.CreateDirectory(oldDir);rig.Write(Path.Combine(oldDir,"session.copper"));File.WriteAllText(Path.Combine(oldDir,"device.xml"),"<device theme='dark' />");
                Check(Legacy.Migrate(oldDir,newDir)&&Rig.Read(Path.Combine(newDir,"session.crankup")).Name==rig.Name&&File.Exists(Path.Combine(newDir,"device.xml")),"settings migration");
                File.WriteAllText(Path.Combine(newDir,"device.xml"),"<device theme='light' />");
                Check(!Legacy.Migrate(oldDir,newDir)&&File.ReadAllText(Path.Combine(newDir,"device.xml")).Contains("light"),"migration overwrote newer settings");
                Check(!Legacy.Migrate(Path.Combine(temp,"missing"),Path.Combine(temp+"-none")),"migration without old settings");
            }finally{foreach(string d in new[]{oldDir,newDir})if(Directory.Exists(d))Directory.Delete(d,true);}
            // My Presets: unique names ignoring case, replace on save, rename, duplicate, import and the Recycle Bin.
            var shelf=new PresetLibrary(Path.Combine(temp,"Presets"));
            shelf.Save(Rig.Factory(0),"  Test Lead ");shelf.Save(Rig.Factory(1),"test lead");
            Check(shelf.Items.Count==1&&shelf.Items[0].Kinds.SequenceEqual(Rig.Factory(1).Pedals.Select(p=>p.Kind)),"saving a taken name replaces that preset");
            shelf.Save(Rig.Factory(2),"Second");
            Check(shelf.Items.Select(p=>p.Name).SequenceEqual(new[]{"Second","test lead"}),"presets sorted by name");
            bool refused=false;try{shelf.Rename(shelf.Named("Second"),"TEST LEAD");}catch(InvalidDataException){refused=true;}Check(refused,"rename refuses a taken name");
            string moved=shelf.Rename(shelf.Named("Second"),"Solo / Verse");
            Check(PresetLibrary.Same(shelf.Named("Solo / Verse").Location,moved)&&Path.GetFileName(moved)=="Solo - Verse.crankup"&&shelf.Items.Count==2,"rename with a slash");
            shelf.Duplicate(shelf.Named("Solo / Verse"));Check(shelf.Named("Solo / Verse copy")!=null,"duplicate");
            string outside=Path.Combine(temp,"outside.crankup");var lead=Rig.Factory(3);lead.Name="Test Lead";lead.Write(outside);
            shelf.Add(new[]{outside});Check(shelf.Named("Test Lead 2")!=null&&shelf.Items.Count==4,"import numbers a taken name");
            string device=shelf.Save(Rig.Factory(0),"CON");Check(Path.GetFileName(device)=="CON-.crankup","reserved file name");
            shelf.Delete(shelf.Named("CON"));Check(!File.Exists(device)&&shelf.Named("CON")==null&&shelf.Items.Count==4,"delete to the Recycle Bin");
            // A saved ASIO driver that is not installed stays in device.xml until another device is applied.
            var gone=new System.Xml.Linq.XElement("device",new System.Xml.Linq.XAttribute("driver","{A}"),new System.Xml.Linq.XAttribute("input",1),new System.Xml.Linq.XAttribute("outputPair",2));
            var now=DeviceSettings.Keep(new System.Xml.Linq.XElement("device",new System.Xml.Linq.XAttribute("driver","{B}"),new System.Xml.Linq.XAttribute("input",-1),
                new System.Xml.Linq.XAttribute("outputPair",0),new System.Xml.Linq.XAttribute("theme","dark")),gone);
            Check((string)now.Attribute("driver")=="{A}"&&(int)now.Attribute("input")==1&&(int)now.Attribute("outputPair")==2&&(string)now.Attribute("theme")=="dark","missing driver kept");
            Check((string)DeviceSettings.Keep(new System.Xml.Linq.XElement("device",new System.Xml.Linq.XAttribute("driver","{B}")),null).Attribute("driver")=="{B}","present driver saved");
            File.WriteAllBytes(wav,new byte[]{1,2,3,4,5,6});rejected=false;
            try{Impulse.Wav(wav);}catch(InvalidDataException){rejected=true;}Check(rejected,"invalid WAV accepted");
            Console.WriteLine("Preset round-trip (incl. embedded IR, duplicate and bypass), atomic overwrite, My Presets, Copperline presets and settings migration, WAV PCM24 import and invalid file checks passed.");return 0;
        }catch(Exception e){Console.Error.WriteLine(e);return 1;}
        finally{Directory.Delete(temp,true);}
    }
}
