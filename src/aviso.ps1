$m = [Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime]
$x = $m::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02)
$t = $x.GetElementsByTagName('text')
$t.Item(0).InnerText = $env:FABELIRA_TITULO
$t.Item(1).InnerText = $env:FABELIRA_TEXTO
$m::CreateToastNotifier('Fabelira').Show((New-Object Windows.UI.Notifications.ToastNotification $x))
