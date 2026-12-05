import 'package:material_ui/material_ui.dart';

import 'screens/home_screen.dart';
import 'screens/sign_in_screen.dart';
import 'src/api.dart';
import 'src/session.dart';

void main() {
  runApp(MarazinApp(session: Session()));
}

class MarazinApp extends StatefulWidget {
  const MarazinApp({super.key, required this.session, this.client});

  final Session session;

  /// Starts signed in with this client (used by tests).
  final ApiClient? client;

  @override
  State<MarazinApp> createState() => _MarazinAppState();
}

class _MarazinAppState extends State<MarazinApp> {
  ApiClient? _client;
  bool _restoring = true;

  @override
  void initState() {
    super.initState();
    if (widget.client != null) {
      _client = widget.client;
      _restoring = false;
    } else {
      widget.session.restore().then((client) => setState(() {
            _client = client;
            _restoring = false;
          }));
    }
  }

  Future<void> _signedIn(ApiClient client) async {
    await widget.session.save(client);
    setState(() => _client = client);
  }

  Future<void> _signOut() async {
    await widget.session.clear();
    setState(() => _client = null);
  }

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Marazin',
      theme: ThemeData(colorSchemeSeed: const Color(0xFF0B5CAD), useMaterial3: true),
      home: _restoring
          ? const Scaffold(body: Center(child: CircularProgressIndicator()))
          : _client == null
              ? SignInScreen(session: widget.session, onSignedIn: _signedIn)
              : HomeScreen(client: _client!, onSignOut: _signOut),
    );
  }
}
