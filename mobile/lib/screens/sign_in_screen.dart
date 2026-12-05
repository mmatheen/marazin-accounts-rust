import 'package:material_ui/material_ui.dart';

import '../src/api.dart';
import '../src/session.dart';

class SignInScreen extends StatefulWidget {
  const SignInScreen({super.key, required this.session, required this.onSignedIn});

  final Session session;
  final Future<void> Function(ApiClient client) onSignedIn;

  @override
  State<SignInScreen> createState() => _SignInScreenState();
}

class _SignInScreenState extends State<SignInScreen> {
  final _server = TextEditingController(text: Session.defaultServer);
  final _email = TextEditingController();
  final _password = TextEditingController();
  bool _busy = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    widget.session.lastServer().then((server) => _server.text = server);
  }

  Future<void> _submit() async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final client = ApiClient(baseUrl: _server.text.trim());
      await client.signIn(_email.text.trim(), _password.text, 'Marazin mobile');
      await widget.onSignedIn(client);
    } on ApiException catch (e) {
      setState(() => _error = e.message);
    } catch (_) {
      setState(() => _error = 'Could not reach the server.');
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.all(24),
          children: [
            const SizedBox(height: 32),
            Text('Marazin', style: Theme.of(context).textTheme.headlineMedium),
            const Text('Approvals and owner dashboard'),
            const SizedBox(height: 32),
            TextField(
              controller: _server,
              decoration: const InputDecoration(labelText: 'Server'),
              keyboardType: TextInputType.url,
            ),
            TextField(
              key: const Key('email'),
              controller: _email,
              decoration: const InputDecoration(labelText: 'Email'),
              keyboardType: TextInputType.emailAddress,
              autofillHints: const [AutofillHints.email],
            ),
            TextField(
              key: const Key('password'),
              controller: _password,
              decoration: const InputDecoration(labelText: 'Password'),
              obscureText: true,
              onSubmitted: (_) => _submit(),
            ),
            if (_error != null)
              Padding(
                padding: const EdgeInsets.only(top: 16),
                child: Text(_error!, style: TextStyle(color: Theme.of(context).colorScheme.error)),
              ),
            const SizedBox(height: 24),
            FilledButton(
              onPressed: _busy ? null : _submit,
              child: Text(_busy ? 'Signing in…' : 'Sign in'),
            ),
          ],
        ),
      ),
    );
  }
}
