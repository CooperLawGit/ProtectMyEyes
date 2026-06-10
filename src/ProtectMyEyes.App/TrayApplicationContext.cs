using ProtectMyEyes.Core;

namespace ProtectMyEyes.App;

internal sealed class TrayApplicationContext : ApplicationContext
{
    private readonly NotifyIcon notifyIcon;
    private readonly System.Windows.Forms.Timer timer;
    private readonly BreakReminderHistory breakReminderHistory = new();
    private EyeCareSettings settings;
    private DateTimeOffset workStartedAt;
    private bool breakActive;

    public TrayApplicationContext(EyeCareSettings settings)
    {
        settings.Validate();
        this.settings = settings;
        workStartedAt = DateTimeOffset.Now;

        notifyIcon = new NotifyIcon
        {
            Icon = AppIcons.Main,
            Text = "ProtectMyEyes",
            Visible = true,
            ContextMenuStrip = BuildMenu()
        };

        timer = new System.Windows.Forms.Timer
        {
            Interval = 1000
        };
        timer.Tick += OnTick;
        timer.Start();
    }

    private ContextMenuStrip BuildMenu()
    {
        var menu = new ContextMenuStrip();
        menu.Items.Add("设置", null, (_, _) => OpenSettings());
        menu.Items.Add("立即护眼", null, (_, _) => ShowProtectionScreen(countSkippedBreak: false));
        menu.Items.Add(new ToolStripSeparator());
        menu.Items.Add("退出", null, (_, _) => ExitThread());
        return menu;
    }

    private void OnTick(object? sender, EventArgs e)
    {
        if (breakActive)
        {
            return;
        }

        if (!EyeCareSchedule.IsBreakDue(workStartedAt, DateTimeOffset.Now, settings))
        {
            return;
        }

        ShowProtectionScreen(countSkippedBreak: true);
    }

    private void ShowProtectionScreen(bool countSkippedBreak)
    {
        if (breakActive)
        {
            return;
        }

        breakActive = true;
        using var screen = new ProtectionScreenForm(settings, breakReminderHistory.EarlyCloseCount);
        screen.ShowDialog();
        breakReminderHistory.RecordBreakCompleted(screen.CompletedNaturally, countSkippedBreak);
        workStartedAt = DateTimeOffset.Now;
        breakActive = false;
    }

    private void OpenSettings()
    {
        using var form = new SettingsForm(settings);
        if (form.ShowDialog() != DialogResult.OK)
        {
            return;
        }

        settings = form.SavedSettings;
        AppSettingsStore.Save(settings);
        workStartedAt = DateTimeOffset.Now;
    }

    protected override void ExitThreadCore()
    {
        timer.Stop();
        timer.Dispose();
        notifyIcon.Visible = false;
        notifyIcon.Dispose();
        base.ExitThreadCore();
    }
}
