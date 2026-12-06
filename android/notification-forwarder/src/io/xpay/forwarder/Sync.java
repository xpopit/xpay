package io.xpay.forwarder;

import android.app.Notification;
import android.app.job.JobInfo;
import android.app.job.JobParameters;
import android.app.job.JobScheduler;
import android.app.job.JobService;
import android.content.ComponentName;
import android.content.Context;
import android.content.RestrictionsManager;
import android.content.SharedPreferences;
import android.content.pm.ApplicationInfo;
import android.os.Bundle;
import android.service.notification.StatusBarNotification;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.io.IOException;
import java.net.URI;
import java.nio.charset.StandardCharsets;
import java.util.UUID;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.ConcurrentHashMap;
import javax.net.ssl.HttpsURLConnection;

public final class Sync extends JobService {
    private static final int PERIODIC = 1;
    private static final int IMMEDIATE = 2;
    private static final int LIMIT = 100;
    private static final long LEASE_MS = 60 * 60 * 1000L;
    private static final ExecutorService WORKER = Executors.newSingleThreadExecutor();
    private final ConcurrentHashMap<JobParameters, Boolean> active = new ConcurrentHashMap<>();

    static void schedule(Context context, boolean immediate) {
        JobScheduler scheduler = context.getSystemService(JobScheduler.class);
        ComponentName service = new ComponentName(context, Sync.class);
        if (scheduler.getPendingJob(PERIODIC) == null) {
            scheduler.schedule(new JobInfo.Builder(PERIODIC, service)
                    .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY).setPersisted(true)
                    .setPeriodic(15 * 60 * 1000L).build());
        }
        if (immediate && scheduler.getPendingJob(IMMEDIATE) == null) {
            scheduler.schedule(new JobInfo.Builder(IMMEDIATE, service)
                    .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY).setMinimumLatency(1000)
                    .setPersisted(true).build());
        }
    }

    private static SharedPreferences state(Context context) {
        return context.getSharedPreferences("forwarder", MODE_PRIVATE);
    }

    private static String managed(Context context, String key) {
        Bundle restrictions = context.getSystemService(RestrictionsManager.class).getApplicationRestrictions();
        if (restrictions.containsKey("server_url") || restrictions.containsKey("device_token")) {
            return restrictions.getString(key, "");
        }
        if ((context.getApplicationInfo().flags & ApplicationInfo.FLAG_DEBUGGABLE) != 0) {
            try (var input = context.openFileInput("enrollment.json")) {
                byte[] bytes = new byte[4097];
                int length = 0;
                for (int read; length < bytes.length
                        && (read = input.read(bytes, length, bytes.length - length)) != -1;) length += read;
                if (length < bytes.length) {
                    return new JSONObject(new String(bytes, 0, length, StandardCharsets.UTF_8)).optString(key);
                }
            } catch (IOException | JSONException ignored) {
                return "";
            }
        }
        return "";
    }

    private static boolean allowed(JSONObject config, String app) throws JSONException {
        JSONArray packages = config.getJSONArray("packages");
        for (int i = 0; i < packages.length(); i++) {
            if (app.equals(packages.getString(i))) return true;
        }
        return false;
    }

    static synchronized void enqueue(Context context, StatusBarNotification notification) {
        SharedPreferences prefs = state(context);
        if (!managed(context, "server_url").equals(prefs.getString("origin", ""))
                || !managed(context, "device_token").equals(prefs.getString("token", ""))) return;
        long age = System.currentTimeMillis() - prefs.getLong("updated", 0);
        if (age < 0 || age >= LEASE_MS) {
            // Config lease expired: refuse new events but count them so the
            // eventual queue_overflow report accounts for the loss.
            prefs.edit().putLong("dropped", prefs.getLong("dropped", 0) + 1).commit();
            return;
        }
        try {
            JSONObject config = new JSONObject(prefs.getString("config", "{}"));
            String app = notification.getPackageName();
            if (!allowed(config, app)) return;
            JSONObject event = new JSONObject().put("id", UUID.randomUUID().toString())
                    .put("type", "notification").put("package", app)
                    .put("posted_at_ms", notification.getPostTime())
                    .put("key", notification.getKey())
                    .put("label", appLabel(context, app));
            Bundle extras = notification.getNotification().extras;
            if (config.optBoolean("include_content") && extras != null
                    && (notification.getNotification().flags & Notification.FLAG_GROUP_SUMMARY) == 0) {
                putText(event, "title", extras.getCharSequence(Notification.EXTRA_TITLE));
                putText(event, "text", extras.getCharSequence(Notification.EXTRA_TEXT));
                putText(event, "bigtext", extras.getCharSequence(Notification.EXTRA_BIG_TEXT));
                putText(event, "subtext", extras.getCharSequence(Notification.EXTRA_SUB_TEXT));
                putText(event, "infotext", extras.getCharSequence(Notification.EXTRA_INFO_TEXT));
            }
            JSONArray queue = new JSONArray(prefs.getString("queue", "[]"));
            if (pendingDuplicate(queue, event)) return;
            if (queue.length() >= LIMIT) {
                prefs.edit().putLong("dropped", prefs.getLong("dropped", 0) + 1).commit();
                schedule(context, true);
                return;
            }
            if (prefs.edit().putString("queue", queue.put(event).toString()).commit()) schedule(context, true);
        } catch (JSONException error) {
            android.util.Log.w("xPayForwarder", "Could not queue notification");
        }
    }

    private static final String[] CONTENT_FIELDS =
            {"title", "text", "bigtext", "subtext", "infotext"};

    private static boolean pendingDuplicate(JSONArray queue, JSONObject event) throws JSONException {
        String key = event.optString("key");
        if (key.isEmpty()) return false;
        for (int i = 0; i < queue.length(); i++) {
            JSONObject queued = queue.getJSONObject(i);
            if (!key.equals(queued.optString("key"))) continue;
            boolean same = true;
            for (String field : CONTENT_FIELDS) {
                if (!event.optString(field).equals(queued.optString(field))) {
                    same = false;
                    break;
                }
            }
            if (same) return true;
        }
        return false;
    }

    private static String appLabel(Context context, String app) {
        try {
            String label = context.getPackageManager()
                    .getApplicationLabel(context.getPackageManager().getApplicationInfo(app, 0))
                    .toString();
            // Keep within the server's 255-char policy so an odd label can
            // never produce a permanent 400 retry loop.
            return label.length() > 255 ? label.substring(0, 255) : label;
        } catch (Exception error) {
            return app;
        }
    }

    private static void putText(JSONObject event, String field, CharSequence value) throws JSONException {
        if (value != null) event.put(field, value.subSequence(0, Math.min(value.length(), 2048)).toString());
    }

    @Override public boolean onStartJob(JobParameters job) {
        active.put(job, true);
        WORKER.execute(() -> {
            boolean retry = false;
            try {
                if (active.containsKey(job)) retry = synchronize(job);
            } catch (IOException | JSONException | IllegalArgumentException error) {
                android.util.Log.w("xPayForwarder", "Server sync failed");
                retry = true;
            } finally {
                if (active.remove(job) != null) jobFinished(job, retry);
            }
        });
        return true;
    }

    @Override public boolean onStopJob(JobParameters job) {
        active.remove(job);
        return true;
    }

    private boolean synchronize(JobParameters job) throws IOException, JSONException {
        SharedPreferences prefs = state(this);
        String origin = managed(this, "server_url");
        String token = managed(this, "device_token");
        synchronized (Sync.class) {
            if (!origin.equals(prefs.getString("origin", "")) || !token.equals(prefs.getString("token", ""))) {
                if (!prefs.edit().clear().putString("origin", origin).putString("token", token).commit()) return true;
            }
        }
        if (origin.isEmpty() || token.isEmpty()) return false;
        URI uri = URI.create(origin);
        if (!"https".equals(uri.getScheme()) || uri.getHost() == null || uri.getUserInfo() != null
                || uri.getQuery() != null || uri.getFragment() != null
                || !(uri.getPath().isEmpty() || uri.getPath().equals("/"))) {
            throw new IOException("Invalid HTTPS server origin");
        }
        JSONObject config;
        try {
            config = new JSONObject(request(uri.resolve("/v1/config"), token, null));
        } catch (RejectedDevice error) {
            synchronized (Sync.class) {
                return !prefs.edit().remove("updated").remove("config").remove("queue").remove("dropped").remove("drop_report").commit();
            }
        }
        synchronized (Sync.class) {
            JSONArray queue = new JSONArray(prefs.getString("queue", "[]"));
            JSONArray permitted = new JSONArray();
            for (int i = 0; i < queue.length(); i++) {
                JSONObject event = queue.getJSONObject(i);
                if (!allowed(config, event.getString("package"))) continue;
                if (!config.getBoolean("include_content")) {
                    event.remove("title");
                    event.remove("text");
                }
                permitted.put(event);
            }
            if (!prefs.edit().putString("config", config.toString()).putString("queue", permitted.toString())
                    .putLong("updated", System.currentTimeMillis()).commit()) return true;
        }
        while (active.containsKey(job) && origin.equals(managed(this, "server_url"))
                && token.equals(managed(this, "device_token"))) {
            JSONObject event;
            long dropped = 0;
            synchronized (Sync.class) {
                JSONArray queue = new JSONArray(prefs.getString("queue", "[]"));
                if (queue.length() > 0) {
                    event = queue.getJSONObject(0);
                } else {
                    dropped = prefs.getLong("dropped", 0);
                    if (dropped == 0) return false;
                    String report = prefs.getString("drop_report", "");
                    event = report.isEmpty() ? new JSONObject().put("id", UUID.randomUUID().toString())
                            .put("type", "queue_overflow").put("count", dropped) : new JSONObject(report);
                    dropped = event.getLong("count");
                    if (!prefs.edit().putString("drop_report", event.toString()).commit()) return true;
                }
            }
            request(uri.resolve("/v1/logs"), token, event);
            synchronized (Sync.class) {
                SharedPreferences.Editor edit = prefs.edit();
                if (dropped > 0) {
                    edit.remove("drop_report").putLong("dropped", prefs.getLong("dropped", 0) - dropped);
                } else {
                    JSONArray queue = new JSONArray(prefs.getString("queue", "[]"));
                    queue.remove(0);
                    edit.putString("queue", queue.toString());
                }
                if (!edit.commit()) return true;
            }
        }
        return false;
    }

    private static final class RejectedDevice extends IOException {}

    private static String request(URI uri, String token, JSONObject event) throws IOException {
        HttpsURLConnection connection = (HttpsURLConnection) uri.toURL().openConnection();
        try {
            connection.setConnectTimeout(8000);
            connection.setReadTimeout(8000);
            connection.setInstanceFollowRedirects(false);
            connection.setRequestProperty("Authorization", "Bearer " + token);
            if (event != null) {
                byte[] bytes = event.toString().getBytes(StandardCharsets.UTF_8);
                connection.setRequestMethod("POST");
                connection.setDoOutput(true);
                connection.setRequestProperty("Content-Type", "application/json");
                connection.setFixedLengthStreamingMode(bytes.length);
                try (var output = connection.getOutputStream()) {
                    output.write(bytes);
                }
            }
            int status = connection.getResponseCode();
            if (status == 401 || status == 403) throw new RejectedDevice();
            if (status != 200 && status != 204) throw new IOException("HTTP " + status);
            if (event != null) return "";
            try (var input = connection.getInputStream(); var output = new java.io.ByteArrayOutputStream()) {
                byte[] buffer = new byte[4096];
                for (int count; (count = input.read(buffer)) != -1;) {
                    if (output.size() + count > 65536) throw new IOException("Config exceeds size limit");
                    output.write(buffer, 0, count);
                }
                return output.toString("UTF-8");
            }
        } finally {
            connection.disconnect();
        }
    }
}
