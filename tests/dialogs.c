// Loaded only by the isolated GTK integration test. Exercise the real chooser.
#include <gtk/gtk.h>
static gboolean answer(gpointer data) {
    GtkFileChooser *chooser = GTK_FILE_CHOOSER(data);
    gchar *path = NULL;
    if (!g_file_get_contents(g_getenv("TEST_CHOICE"), &path, NULL, NULL))
        return G_SOURCE_CONTINUE;
    if (*path) {
        if (gtk_file_chooser_get_action(chooser) == GTK_FILE_CHOOSER_ACTION_SAVE) {
            gchar *dir = g_path_get_dirname(path), *name = g_path_get_basename(path);
            gtk_file_chooser_set_current_folder(chooser, dir);
            gtk_file_chooser_set_current_name(chooser, name);
            g_free(dir);
            g_free(name);
        } else gtk_file_chooser_set_filename(chooser, path);
    }
    g_free(path);
    return G_SOURCE_REMOVE;
}
static gboolean respond(gpointer data) {
    gchar *path = NULL;
    if (!g_file_get_contents(g_getenv("TEST_CHOICE"), &path, NULL, NULL))
        return G_SOURCE_CONTINUE;
    if (*path) {
        gchar *selected = gtk_file_chooser_get_filename(GTK_FILE_CHOOSER(data));
        gboolean ready = g_strcmp0(selected,path)==0;
        g_free(selected);
        if (!ready) {g_free(path); return G_SOURCE_CONTINUE;}
    }
    gtk_dialog_response(GTK_DIALOG(data), *path ? GTK_RESPONSE_ACCEPT : GTK_RESPONSE_CANCEL);
    g_free(path);
    return G_SOURCE_REMOVE;
}
static gboolean shown(GSignalInvocationHint *hint, guint n, const GValue *args, gpointer data) {
    gpointer widget = g_value_get_object(args);
    if (GTK_IS_FILE_CHOOSER_DIALOG(widget)) {
        g_assert(gtk_window_get_modal(GTK_WINDOW(widget)));
        g_assert(gtk_window_get_transient_for(GTK_WINDOW(widget)));
        g_timeout_add(200,answer,widget);
        g_timeout_add(400,respond,widget);
    }
    return TRUE;
}
G_MODULE_EXPORT void gtk_module_init(gint *argc, gchar ***argv) {
    g_type_class_ref(GTK_TYPE_WIDGET);
    g_signal_add_emission_hook(g_signal_lookup("show",GTK_TYPE_WIDGET),0,shown,NULL,NULL);
}
