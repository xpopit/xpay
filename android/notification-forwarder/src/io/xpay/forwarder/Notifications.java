package io.xpay.forwarder;

import android.service.notification.NotificationListenerService;
import android.service.notification.StatusBarNotification;

public final class Notifications extends NotificationListenerService {
    @Override public void onListenerConnected() {
        Sync.schedule(this, true);
    }

    @Override public void onNotificationPosted(StatusBarNotification notification) {
        Sync.enqueue(this, notification);
    }
}
