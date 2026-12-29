using System;
using System.Diagnostics;
using System.Drawing;
using System.Globalization;
using System.IO;
using System.IO.Compression;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Windows.Forms;
using Microsoft.Win32;
[assembly: AssemblyTitle("Echo Setup")]
[assembly: AssemblyCompany("tosentai")]
[assembly: AssemblyVersion("1.0.0.0")]

internal sealed class Setup : Form {
    const string Version = "1.0.0";
    const string RunKey = @"Software\Microsoft\Windows\CurrentVersion\Run";
    const string RemoveKey = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\app.tosentai.echo";
    static readonly string Local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
    static readonly string Root = Path.Combine(Local, @"Programs\tosentai\Echo");
    static readonly string History = Path.Combine(Local, "app.tosentai.echo");
    static readonly string Binary = Path.Combine(Root,"Echo.exe");
    static readonly string Remove = Path.Combine(Root,"Uninstall.exe");
    static readonly string StartLink = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs), "Echo.lnk");
    static readonly string DesktopLink = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory), "Echo.lnk");
    static readonly string Me = Application.ExecutablePath;
    static bool English = CultureInfo.CurrentUICulture.TwoLetterISOLanguageName == "en";
    static string T(string ua,string en){return English?en:ua;}
    static bool Installed {get {return File.Exists(Binary);}}
    static string Quote(string s){return "\""+s+"\"";}
    [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
    CheckBox first;
#if !UNINSTALL
    CheckBox second,third;
#endif
    Button action;
    [STAThread] static int Main(string[] args){
        try{
#if QA
            if(args.Length==1 && args[0]=="--check"){
                var check=Path.Combine(Path.GetDirectoryName(Me),"qa-"+Guid.NewGuid().ToString("N"));
                Directory.CreateDirectory(check);
                Extract("payload",Path.Combine(check,"Echo.exe"));
                Extract("remove",Path.Combine(check,"Uninstall.exe"));
                File.WriteAllText(Path.Combine(Path.GetDirectoryName(Me),"qa-path.txt"),check);
                Application.EnableVisualStyles();
                using(var ui=new Setup()){
                    ui.Opacity=0;
                    ui.ShowInTaskbar=false;
                    ui.Show();
                    ui.PerformLayout();
                    if(ui.Controls.Count<9)throw new InvalidDataException("Installer controls missing");
                    using(var preview=new Bitmap(ui.Width,ui.Height)){
                        ui.DrawToBitmap(preview,new Rectangle(0,0,ui.Width,ui.Height));
                        preview.Save(Path.Combine(check,"setup.png"));
                    }
                }
                return 0;
            }
#endif
            SetProcessDPIAware(); Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            Application.Run(new Setup());return 0;
        } catch(Exception ex){
#if QA
            File.WriteAllText(Path.Combine(Path.GetDirectoryName(Me),"qa-error.txt"),ex.ToString());return 1;
#else
            MessageBox.Show(ex.Message,"Echo",MessageBoxButtons.OK,MessageBoxIcon.Error);return 1;
#endif
            }
    }
    Label Caption(string text,int x,int y,int width,int height,float size,bool bold){
        var l = new Label{Text=text,Location=new Point(x,y),Size=new Size(width,height),Font=new Font("Segoe UI",size,bold?FontStyle.Bold:FontStyle.Regular),ForeColor=bold?Color.White:Color.FromArgb(189,189,189)};
        Controls.Add(l);return l;
    }
    CheckBox Option(string text,int y,bool value){
        var c=new CheckBox{Text=text,Location=new Point(32,y),Size=new Size(420,30),Checked=value,FlatStyle=FlatStyle.Flat};
        Controls.Add(c);return c;
    }
    Button Clicker(string text,int x,int y,int width,bool primary){
        var b=new Button{Text=text,FlatStyle=FlatStyle.Flat,Location=new Point(x,y),Size=new Size(width,37),BackColor=primary?Color.FromArgb(230,230,230):Color.FromArgb(46,46,46),ForeColor=primary?Color.FromArgb(24,24,24):Color.White,Cursor=Cursors.Hand};
        b.FlatAppearance.BorderSize=0;Controls.Add(b);return b;
    }
    Setup(){
        Text="Echo"; Icon=Icon.ExtractAssociatedIcon(Me); StartPosition=FormStartPosition.CenterScreen;
        AutoScaleDimensions=new SizeF(96,96);AutoScaleMode=AutoScaleMode.Dpi;
        FormBorderStyle=FormBorderStyle.FixedDialog;MaximizeBox=false;MinimizeBox=false;
        Font=new Font("Segoe UI",10f);ForeColor=Color.White;BackColor=Color.FromArgb(22,22,22);
        ClientSize=new Size(478,370);
        Build();
    }
    void Build(){
        Controls.Clear();
        var icon=Icon.ToBitmap();
        Controls.Add(new PictureBox{Image=icon,Location=new Point(30,27),Size=new Size(39,39),SizeMode=PictureBoxSizeMode.Zoom});
        Caption("Echo",80,26,130,42,18,true);Caption("v"+Version,160,38,100,25,9,false);
        Clicker(English?"UA":"EN",394,26,52,false).Click+=delegate{English=!English;Build();};
#if UNINSTALL
        string go=T("Видалити","Uninstall");
        Caption(T("Видалити Echo з цього ПК?","Uninstall Echo from this PC?"),30,90,420,38,15,true);
        Caption(T("Буде видалено програму, ярлики та автозапуск. За замовчуванням історія залишиться на цьому ПК.","The app, shortcuts and startup entry will be removed. Local history is kept by default."),30,136,420,62,10,false);
        first=Option(T("Також видалити історію та налаштування","Also erase history and preferences"),214,false);
#else
        string go=Installed?T("Оновити","Update"):T("Встановити","Install");
        Caption(go+" Echo",30,90,420,38,15,true);Caption(Root,31,132,415,48,9,false);
        bool auto=false, readStartup=true;
        try {auto=Convert.ToString(Registry.GetValue("HKEY_CURRENT_USER\\"+RunKey,"Echo",null)).IndexOf(Binary,StringComparison.OrdinalIgnoreCase)>=0;}
        catch(System.Security.SecurityException){readStartup=false;}
        catch(UnauthorizedAccessException){readStartup=false;}
        first=Option(T("Запускати разом із Windows","Start with Windows"),182,auto);first.Enabled=readStartup;
        second=Option(T("Створити ярлик на робочому столі","Create desktop shortcut"),216,!Installed||File.Exists(DesktopLink));
        third=Option(T("Відкрити Echo після встановлення","Launch Echo when finished"),250,true);
#endif
        Clicker(T("Скасувати","Cancel"),176,306,108,false).Click+=delegate{Close();};
        action=Clicker(go,296,306,150,true);
        action.Click+=delegate{
            try{
                action.Enabled=false;UseWaitCursor=true;
                foreach(var proc in Process.GetProcessesByName("Echo")){
                    using(proc){if(!proc.HasExited&&String.Equals(proc.MainModule.FileName,Binary,StringComparison.OrdinalIgnoreCase))
                        throw new Exception(T("Заверши Echo через меню в треї та повтори спробу.","Exit Echo from the tray menu and try again."));}
                }
#if UNINSTALL
                if(first.Checked&&MessageBox.Show(T("Остаточно видалити локальну історію?","Permanently erase local history?"),"Echo",MessageBoxButtons.YesNo,MessageBoxIcon.Warning)!=DialogResult.Yes)return;
                Uninstall(first.Checked);
#else
                Install(first.Enabled?(bool?)first.Checked:null,second.Checked);
                if(third.Checked) Process.Start(Binary);
#endif
                Close();
            }catch(Exception e){MessageBox.Show(this,e.Message,"Echo",MessageBoxButtons.OK,MessageBoxIcon.Error);}
            finally{UseWaitCursor=false;action.Enabled=true;}
        };
    }
    static void Startup(bool on){
        using(var k=Registry.CurrentUser.CreateSubKey(RunKey)){
            if(on)k.SetValue("Echo",Quote(Binary)+" --startup");
            else if(Convert.ToString(k.GetValue("Echo")).IndexOf(Binary,StringComparison.OrdinalIgnoreCase)>=0)k.DeleteValue("Echo",false);
        }
    }
    static void Link(string path,bool create){
        var shell=Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell"));
        try{
            dynamic shortcut=((dynamic)shell).CreateShortcut(path);
            try{
                if(File.Exists(path)&&!String.Equals(shortcut.TargetPath,Binary,StringComparison.OrdinalIgnoreCase))return;
                if(!create){File.Delete(path);return;}
                shortcut.TargetPath=Binary;shortcut.WorkingDirectory=Root;shortcut.IconLocation=Binary+",0";shortcut.Save();
            }finally{Marshal.FinalReleaseComObject(shortcut);}
        }finally{Marshal.FinalReleaseComObject(shell);}
    }
    static void Uninstall(bool erase){
        if(!String.Equals(Me,Remove,StringComparison.OrdinalIgnoreCase))throw new IOException("Unexpected uninstaller path.");
        Link(StartLink,false);Link(DesktopLink,false);Startup(false);
        if(erase && Directory.Exists(History)){
            if((File.GetAttributes(History)&FileAttributes.ReparsePoint)!=0)throw new IOException("Unexpected history path.");
            Directory.Delete(History,true);
        }
        File.Delete(Binary);
        Registry.CurrentUser.DeleteSubKeyTree(RemoveKey,false);
        File.Move(Me,Path.Combine(Path.GetTempPath(),"echo-removed-"+Guid.NewGuid().ToString("N")+".tmp"));
        if(Directory.GetFileSystemEntries(Root).Length==0)Directory.Delete(Root);
    }
    static void Extract(string resource,string target){
        using(var raw=Assembly.GetExecutingAssembly().GetManifestResourceStream(resource))
        using(var compressed=new GZipStream(raw,CompressionMode.Decompress))
        using(var dest=File.Open(target,FileMode.CreateNew,FileAccess.Write,FileShare.None))compressed.CopyTo(dest);
        if(new FileInfo(target).Length<4096)throw new InvalidDataException();
    }
    static void Install(bool? auto,bool desktop){
        Directory.CreateDirectory(Root);
        if((File.GetAttributes(Root)&FileAttributes.ReparsePoint)!=0)throw new IOException("Unexpected installation path.");
        var tmp=Path.Combine(Root,Guid.NewGuid().ToString("N"));
        try{
            Extract("payload",tmp+".app");Extract("remove",tmp+".un");
            if(File.Exists(Remove))File.Replace(tmp+".un",Remove,null);else File.Move(tmp+".un",Remove);
            if(File.Exists(Binary))File.Replace(tmp+".app",Binary,null);else File.Move(tmp+".app",Binary);
        }finally{File.Delete(tmp+".app");File.Delete(tmp+".un");}
        using(var k=Registry.CurrentUser.CreateSubKey(RemoveKey)){
            k.SetValue("DisplayName","Echo");k.SetValue("DisplayVersion",Version);k.SetValue("DisplayIcon",Binary);
            k.SetValue("Publisher","tosentai");k.SetValue("InstallLocation",Root);k.SetValue("UninstallString",Quote(Remove));
            k.SetValue("NoModify",1);k.SetValue("NoRepair",1);k.SetValue("EstimatedSize",(int)(new FileInfo(Binary).Length/1024));
        }
        Link(StartLink,true);Link(DesktopLink,desktop);if(auto.HasValue)Startup(auto.Value);
    }
}


