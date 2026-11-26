using System;
using System.Diagnostics;
using System.IO;
using System.Net;
using System.Windows.Forms;

internal static class ZetXInstaller
{
    private const string DefaultDownloadUrl = "https://github.com/OWNER/REPOSITORY/releases/latest/download/ZetX-x86_64.exe";

    [STAThread]
    private static void Main(string[] arguments)
    {
        var downloadUrl = arguments.Length > 0 && Uri.IsWellFormedUriString(arguments[0], UriKind.Absolute)
            ? arguments[0]
            : Environment.GetEnvironmentVariable("ZETX_INSTALLER_URL") ?? DefaultDownloadUrl;

        if (downloadUrl.IndexOf("OWNER/REPOSITORY", StringComparison.Ordinal) >= 0)
        {
            MessageBox.Show("Set ZETX_INSTALLER_URL or pass the release URL as the first argument.", "ZetX Installer");
            return;
        }

        var downloadPath = Path.Combine(Path.GetTempPath(), "ZetXSetup.exe");
        try
        {
            ServicePointManager.SecurityProtocol = (SecurityProtocolType)3072;
            using (var client = new WebClient())
            {
                client.DownloadFile(downloadUrl, downloadPath);
            }
            Process.Start(new ProcessStartInfo(downloadPath) { UseShellExecute = true });
        }
        catch (Exception error)
        {
            MessageBox.Show(error.Message, "ZetX Installer", MessageBoxButtons.OK, MessageBoxIcon.Error);
        }
    }
}
